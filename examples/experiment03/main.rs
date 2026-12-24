//! Experiment 03. Only the final observer knows arithmetic labels.
mod observer;
mod search;
mod terms;
#[cfg(test)]
mod tests;

use search::{compare, Outcome, Pair, Partition, Validation, LIMIT};
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;
use terms::{Language, Samples, Value, FUEL};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn file(dir: &Path, name: &str) -> Result<BufWriter<File>> {
    Ok(BufWriter::new(File::create_new(dir.join(name))?))
}

fn value(v: Value) -> String {
    match v {
        Ok(x) => x.to_string(),
        Err(e) => format!("{e:?}"),
    }
}
fn evidence(w: &mut impl Write, result: Outcome) -> Result<()> {
    write!(w, "{}", result.status())?;
    match result {
        Outcome::Survived => writeln!(w, "\t\t\t")?,
        Outcome::Refuted(p, x, y) => writeln!(w, "\t{p:?}\t{x}\t{y}")?,
        Outcome::Unresolved(p, x, y) => writeln!(w, "\t{p:?}\t{}\t{}", value(x), value(y))?,
    }
    Ok(())
}

fn archive(
    dir: &Path,
    lang: &Language,
    s: &Samples,
    screen: &Partition,
    challenge: &Partition,
) -> Result<()> {
    let mut w = file(dir, "vocabulary.tsv")?;
    writeln!(w, "function\tselected\tdefinition")?;
    for f in lang.arena.ids() {
        writeln!(
            w,
            "{}\t{}\t{}",
            f.index(),
            lang.vocabulary.contains(&f),
            lang.arena.render(f)
        )?;
    }
    w.flush()?;
    let mut w = file(dir, "terms.tsv")?;
    let mut outputs = file(dir, "observations.tsv")?;
    writeln!(w, "id\tsize\tterm\toccurrences\tgroup_1\tgroup_2")?;
    writeln!(
        outputs,
        "term\tgrid\tgroup\tstatus\toutputs_or_errors\tfirst_failed_input"
    )?;
    for (i, t) in lang.terms.iter().enumerate() {
        write!(w, "{i}\t{}\t{}\t{}", t.size, t.text, t.uses)?;
        for (m, g) in [(1, screen), (2, challenge)] {
            let group = g.membership[i];
            let label = group.map_or(String::new(), |id| id.to_string());
            write!(w, "\t{label}")?;
            if group.is_some() && group != Some(i) {
                continue;
            }
            let mut values = vec![];
            let mut failure = String::new();
            for (j, &v) in s.values[i].iter().enumerate() {
                if m == 1 && !s.small.contains(&j) {
                    continue;
                }
                values.push(value(v));
                if v.is_err() && failure.is_empty() {
                    failure = format!("{:?}", s.cube[j]);
                }
            }
            let status = if group.is_some() {
                "ok"
            } else if m == 1 {
                "screen_failed"
            } else {
                "unresolved"
            };
            writeln!(
                outputs,
                "{i}\t{m}\t{label}\t{status}\t{}\t{failure}",
                values.join(",")
            )?;
        }
        writeln!(w)?;
    }
    w.flush()?;
    outputs.flush()?;
    Ok(())
}

fn run(dir: &Path, pilot: bool) -> Result<()> {
    fs::create_dir(dir)?;
    let lang = Language::new(pilot)?;
    let terms = &lang.terms;
    let mut config = file(dir, "config.tsv")?;
    let mode = if pilot { "pilot" } else { "main" };
    writeln!(
        config,
        "key\tvalue\nversion\t1\nmode\t{mode}\nsource\texperiment02_diversity"
    )?;
    writeln!(
        config,
        "variables\t3\nmax_size\t5\nfuel\t{FUEL}\ngrids\t1,2,5"
    )?;
    writeln!(
        config,
        "pair_limit\t1000000\nshortlist\t{LIMIT}\nshuffle\tSplitMix64_Fisher_Yates\nseeds\t0..9"
    )?;
    config.flush()?;
    let s = Samples::new(&lang, FUEL);
    let screen = Partition::new(&s, true);
    let challenge = Partition::new(&s, false);
    archive(dir, &lang, &s, &screen, &challenge)?;
    let mut summary = file(dir, "summary.tsv")?;
    writeln!(summary, "metric\tcount")?;
    writeln!(summary, "terms\t{}", terms.len())?;
    for (grid, p) in [(1, &screen), (2, &challenge)] {
        writeln!(summary, "groups_{grid}\t{}", p.groups.len())?;
        writeln!(
            summary,
            "incomplete_terms_{grid}\t{}",
            p.membership.iter().filter(|g| g.is_none()).count()
        )?;
        writeln!(summary, "pairs_{grid}\t{}", p.count())?;
    }
    let mut log = file(dir, "challenges.tsv")?;
    writeln!(
        log,
        "grid\tcandidate\tleft\tright\tstatus\tinput\tleft_value\tright_value"
    )?;
    let (mut refuted, mut unresolved) = (0, 0);
    for (a, b) in screen.pairs() {
        if challenge.membership[a].is_some() && challenge.membership[a] == challenge.membership[b] {
            continue;
        }
        let result = compare(&s.cube, &s.values[a], &s.values[b]);
        let count = match result {
            Outcome::Refuted(..) => &mut refuted,
            Outcome::Unresolved(..) => &mut unresolved,
            Outcome::Survived => unreachable!(),
        };
        *count += 1;
        if *count <= 20 {
            write!(log, "2\t\t{a}\t{b}\t")?;
            evidence(&mut log, result)?;
        }
    }
    assert_eq!(screen.count(), challenge.count() + refuted + unresolved);
    writeln!(summary, "refuted_2\t{refuted}\nunresolved_2\t{unresolved}")?;
    if challenge.count() > 1_000_000 {
        return Err("pair limit exceeded for fixed size-five protocol".into());
    }
    let pool = search::candidates(terms, &s, &challenge);
    let ranks = search::rank(&pool);
    let mut frozen = vec![false; pool.len()];
    let mut w = file(dir, "rankings.tsv")?;
    write!(w, "rank")?;
    for r in &ranks {
        write!(w, "\t{}", r.policy)?;
    }
    writeln!(w)?;
    for i in 0..pool.len() {
        write!(w, "{}", i + 1)?;
        for r in &ranks {
            let id = r.order[i];
            if i < LIMIT {
                frozen[id] = true;
            }
            write!(w, "\t{id}")?;
        }
        writeln!(w)?;
    }
    w.flush()?;
    // All policies are frozen before any validation tuple is evaluated.
    let mut validation = Validation::new(&lang, &s);
    let mut checked = Vec::new();
    let mut w = file(dir, "candidates.tsv")?;
    writeln!(w,"candidate\tleft\tright\tlhs\trhs\tmultiplicity\tsize\tvariables\tdiversity\tsaving\tvalidation")?;
    let mut queue = file(dir, "proof_queue.tsv")?;
    writeln!(queue, "candidate\tleft\tright\tlhs\trhs")?;
    for (id, c) in pool.iter().enumerate() {
        let (a, b) = c.key;
        let result = frozen[id].then(|| validation.check(c.key));
        let status = result.map_or("untested", |r| r.status());
        let fields = format!("{id}\t{a}\t{b}\t{}\t{}", terms[a].text, terms[b].text);
        writeln!(
            w,
            "{fields}\t{}\t{}\t{}\t{}\t{}\t{status}",
            c.multiplicity, c.size, c.variables, c.diversity, c.saving
        )?;
        if let Some(r) = result {
            write!(log, "5\t{id}\t{a}\t{b}\t")?;
            evidence(&mut log, r)?;
            if r == Outcome::Survived {
                writeln!(queue, "{fields}")?;
            }
        }
        checked.push(result);
    }
    log.flush()?;
    w.flush()?;
    queue.flush()?;
    writeln!(
        summary,
        "canonical\t{}\nuntested_5\t{}",
        pool.len(),
        checked.iter().filter(|r| r.is_none()).count()
    )?;
    let mut scores = file(dir, "policies.tsv")?;
    writeln!(scores, "policy\tselected\tsurvived\trefuted\tunresolved")?;
    let all: Vec<_> = (0..pool.len()).filter(|&i| frozen[i]).collect();
    for (name, ids) in ranks
        .iter()
        .map(|r| (r.policy.as_str(), &r.order[..LIMIT.min(pool.len())]))
        .chain([("union", all.as_slice())])
    {
        let mut n = [0; 3];
        for &id in ids {
            n[match checked[id].unwrap() {
                Outcome::Survived => 0,
                Outcome::Refuted(..) => 1,
                Outcome::Unresolved(..) => 2,
            }] += 1;
        }
        writeln!(
            scores,
            "{name}\t{}\t{}\t{}\t{}",
            ids.len(),
            n[0],
            n[1],
            n[2]
        )?;
    }
    scores.flush()?;
    summary.flush()?;
    observer::report(dir, &lang, &s, &pool, &ranks, &checked)?;
    File::create_new(dir.join("COMPLETE"))?;
    Ok(())
}

fn replay(pilot: bool, (a, b): Pair) -> Result<()> {
    let lang = Language::new(pilot)?;
    if a == b || a >= lang.terms.len() || b >= lang.terms.len() {
        return Err("expected two distinct valid term IDs".into());
    }
    println!("{} = {}", lang.terms[a].text, lang.terms[b].text);
    for m in [1, 2, 5] {
        let cube = terms::points(m);
        let sample = |id: usize| {
            cube.iter()
                .map(|p| lang.arena.eval_expr(lang.terms[id].expr, p, FUEL))
                .collect::<Vec<_>>()
        };
        let outcome = compare(&cube, &sample(a), &sample(b));
        print!("0..{m}\t");
        evidence(&mut std::io::stdout(), outcome)?;
    }
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [dir] => {
            let root = Path::new(dir);
            fs::create_dir(root)?;
            run(&root.join("pilot"), true)?;
            run(&root.join("main"), false)?;
            File::create_new(root.join("COMPLETE"))?;
            Ok(())
        }
        [flag, mode, a, b] if flag == "--pair" && matches!(mode.as_str(), "main" | "pilot") => {
            replay(mode == "pilot", (a.parse()?, b.parse()?))
        }
        _ => Err("usage: experiment03 NEW_DIRECTORY | --pair pilot|main LEFT RIGHT".into()),
    }
}
