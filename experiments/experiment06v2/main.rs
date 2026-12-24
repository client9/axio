//! Do learned shapes transfer? All arms share one proof run through the
//! smaller sizes and differ only in how they rank shapes of the largest size.
#[allow(dead_code)]
#[path = "../experiment05/archive.rs"]
mod archive;
#[allow(dead_code)]
#[path = "../experiment06/arm.rs"]
mod arm;
#[path = "../experiment04/checker.rs"]
mod checker;
#[allow(dead_code)]
#[path = "../experiment04/input.rs"]
mod input;
#[allow(dead_code)]
#[path = "../experiment05/language.rs"]
mod language;
#[allow(dead_code)]
#[path = "../experiment06/order.rs"]
mod order;
mod outcome;
#[allow(dead_code)]
#[path = "../experiment05/pattern.rs"]
mod pattern;
#[allow(dead_code)]
#[path = "../experiment06/plan.rs"]
mod plan;
#[allow(dead_code)]
#[path = "../experiment06/pool.rs"]
mod pool;
#[allow(dead_code)]
#[path = "../experiment06/report.rs"]
mod report;
#[allow(dead_code)]
#[path = "../experiment04/search.rs"]
mod search;
#[allow(dead_code)]
#[path = "../experiment06/select.rs"]
mod select;
mod settings;
mod shapes;
mod stage;
#[allow(dead_code)]
#[path = "../experiment04/syntax.rs"]
mod syntax;
#[path = "../experiment06/templates.rs"]
mod templates;
#[cfg(test)]
mod tests;

use arm::Context;
use order::Arm;
use plan::Plan;
use pool::Pool;
use report::Verdict;
use settings::Settings;
use shapes::Split;
use stage::{Limits, Run, Stop};
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};
use syntax::{definitions, Definition};
use templates::Library;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Clone)]
struct Output {
    path: PathBuf,
    replay: bool,
}

impl Output {
    fn root(path: &Path, replay: bool) -> Result<Self> {
        if replay {
            input::complete(path)?;
        } else {
            fs::create_dir(path)?;
        }
        Ok(Self {
            path: path.into(),
            replay,
        })
    }
    fn path_in(&self, name: &str) -> Self {
        Self {
            path: self.path.join(name),
            replay: self.replay,
        }
    }
    fn sub(&self, name: &str) -> Result<Self> {
        let out = self.path_in(name);
        if !self.replay {
            fs::create_dir(&out.path)?;
        }
        Ok(out)
    }
    fn write(&self, name: &str, content: &str) -> Result<()> {
        let path = self.path.join(name);
        if self.replay {
            if fs::read_to_string(&path)? != content {
                return Err(format!("replay mismatch in {}", path.display()).into());
            }
        } else {
            fs::write(path, content)?;
        }
        Ok(())
    }
}

fn configure(dir: &Output) -> Result<()> {
    dir.write("config.tsv", settings::TEXT)?;
    dir.write("inherited.tsv", plan::TEXT)?;
    dir.write("frozen-05.tsv", templates::FROZEN)
}

fn context<'a>(
    label: &str,
    vocabulary: &str,
    defs: &'a [Definition],
    pool: &'a Pool,
    library: &'a Library,
) -> Context<'a> {
    Context {
        source: format!(
            "{label}/{:016x}",
            archive::fingerprint(vocabulary.as_bytes())
        ),
        defs,
        pool,
        library,
        matches: pool
            .candidates
            .iter()
            .map(|c| library.best(&c.equation))
            .collect(),
    }
}

/// Write the pool, shapes and orders, then apply the stop checks.
fn prepare(ctx: &Context, s: &Settings, dir: &Output) -> Result<(Split, Vec<Arm>, bool)> {
    let p = ctx.pool;
    let support = ctx.support();
    let split = Split::new(p, &support, s.within);
    let arms = shapes::arms(&split, s);
    shapes::validate(&split, &arms)?;
    dir.write("counts.tsv", &format!(
        "stage\tcount\nterms\t{}\nincomplete_terms\t{}\nraw_pairs\t{}\ndistinct\t{}\nsingle_unfolds\t{}\nshared\t{}\nlargest\t{}\nshapes\t{}\n",
        p.terms, p.incomplete, p.raw_pairs, p.distinct, p.unfolds, split.shared.len(), split.largest.len(), split.shapes.len()
    ))?;
    let mut text = String::from("template\tsupport\tpattern\n");
    for (i, t) in ctx.library.templates.iter().enumerate() {
        writeln!(text, "{i}\t{}\t{}", t.support, t.name)?;
    }
    dir.write("templates.tsv", &text)?;
    let mut text = String::from("stratum\tscore\tcount\tshape\n");
    for x in &split.shapes {
        let name = &p.strata[x.stratum].1;
        writeln!(
            text,
            "{}\t{}\t{}\t{name}",
            x.stratum,
            x.score,
            x.members.len()
        )?;
    }
    dir.write("shapes.tsv", &text)?;
    let mut text = String::from("candidate\tsize\tstratum\tsupport\tlhs\trhs\n");
    for (i, c) in p.candidates.iter().enumerate() {
        let (a, b) = (&c.equation.0, &c.equation.1);
        writeln!(
            text,
            "{i}\t{}\t{}\t{}\t{a}\t{b}",
            c.size, c.stratum, support[i]
        )?;
    }
    dir.write("pool.tsv", &text)?;
    let mut text = String::from("arm\torder_fnv1a\n");
    for a in &arms {
        let ids: Vec<_> = a.order.iter().map(usize::to_string).collect();
        let hash = archive::fingerprint(ids.join("\n").as_bytes());
        writeln!(text, "{}\t{hash:016x}", a.name)?;
    }
    dir.write("orders.tsv", &text)?;
    let pass = report::checks(dir, &shapes::stop_checks(&split, &arms, s))?;
    Ok((split, arms, pass))
}

fn limits(plan: &Plan, s: &Settings, budget: usize) -> Limits {
    Limits {
        budget,
        goal: plan.goal_limit,
        candidates: s.candidates,
    }
}

fn shared_stage(
    ctx: &Context,
    split: &Split,
    plan: &Plan,
    s: &Settings,
    dir: &Output,
) -> Result<Run> {
    let arm = Arm {
        name: "shared".into(),
        order: split.shared.clone(),
    };
    stage::run(
        ctx,
        &arm,
        &[],
        limits(plan, s, s.shared),
        &dir.sub("shared")?,
    )
}

fn verdict_only(dir: &Output, verdict: Verdict) -> Result<Verdict> {
    let text = format!("condition\tresult\nverdict\t{}\n", verdict.name());
    dir.write("decision.tsv", &text)?;
    Ok(verdict)
}

fn compare(
    label: &str,
    vocabulary: &str,
    library: &Library,
    plan: &Plan,
    s: &Settings,
    dir: &Output,
) -> Result<(Verdict, Vec<Run>)> {
    let defs = definitions(vocabulary)?;
    dir.write("vocabulary.tsv", vocabulary)?;
    let pool = Pool::build(&defs, plan)?;
    let ctx = context(label, vocabulary, &defs, &pool, library);
    let (split, arms, pass) = prepare(&ctx, s, dir)?;
    if !pass {
        return Ok((verdict_only(dir, Verdict::Uninformative)?, vec![]));
    }
    let shared = shared_stage(&ctx, &split, plan, s, dir)?;
    if shared.stop != Stop::Finished {
        dir.write(
            "theorems.tsv",
            &outcome::theorems(&ctx, [&shared].into_iter())?,
        )?;
        return Ok((verdict_only(dir, Verdict::Inconclusive)?, vec![shared]));
    }
    let evidence = dir.sub("arms")?;
    let runs = stage::run_all(
        &ctx,
        &arms,
        &shared.proofs,
        limits(plan, s, s.measured),
        &evidence,
    )?;
    let scores = outcome::scores(
        &ctx,
        &split,
        &shared,
        &runs,
        s.measured,
        s.min_taken,
        &evidence,
    )?;
    let verdict = outcome::write(&shared, &runs, &scores, s, dir)?;
    let all = std::iter::once(&shared).chain(&runs);
    dir.write("theorems.tsv", &outcome::theorems(&ctx, all)?)?;
    Ok((verdict, runs))
}

struct Training {
    vocabulary: String,
    defs: Vec<Definition>,
    library: Library,
}

impl Training {
    fn load(root: &Path) -> Result<Self> {
        input::complete(root)?;
        templates::verify(root)?;
        let vocabulary = fs::read_to_string(root.join("vocabulary.tsv"))?;
        Ok(Self {
            defs: definitions(&vocabulary)?,
            library: Library::load(root)?,
            vocabulary,
        })
    }
}

/// Suite B opens only after a positive version 2 run on suite A passes the
/// second evaluator.
fn unlock(first: &Path, evidence: &Path) -> Result<()> {
    let sealed = |why: &str| -> Result<()> { Err(format!("suite B stays sealed: {why}").into()) };
    input::complete(first)?;
    let read = |name: &str| fs::read_to_string(first.join(name));
    if read("config.tsv")? != settings::TEXT
        || read("suite.tsv")?.lines().nth(1) != Some("suite\tA")
    {
        return sealed("wrong suite A run");
    }
    if !read("decision.tsv")?.lines().any(|l| l == "verdict\thelps") {
        return sealed("suite A does not meet the decision rule");
    }
    let hash = |name: &str| -> Result<String> {
        let bytes = fs::read(first.join(name))?;
        Ok(format!("{:016x}", archive::fingerprint(&bytes)))
    };
    let expected = format!(
        "status\tpass\ntheorems\t{}\nvocabulary\t{}\n",
        hash("theorems.tsv")?,
        hash("vocabulary.tsv")?
    );
    if !fs::read_to_string(evidence)?.starts_with(&expected) {
        return sealed("independent check missing or failed");
    }
    Ok(())
}

fn suite(root: &Path, path: &Path, second: bool, replay: bool) -> Result<()> {
    let (plan, s) = (Plan::load()?, Settings::load()?);
    if !s.frozen {
        return Err("version 2 settings are not frozen, so no suite may run".into());
    }
    let training = Training::load(root)?;
    let selection = select::select(&plan, &training.defs, &pool::build_arena(&training.defs)?)?;
    let chosen = selection.suite(second, plan.operations)?;
    let label = if second { "B" } else { "A" };
    let dir = Output::root(path, replay)?;
    configure(&dir)?;
    let mut about = format!("key\tvalue\nsuite\t{label}\n");
    if second {
        let other = selection.suite(false, plan.operations)?.archive_ids;
        let shared: Vec<_> = other.intersection(&chosen.archive_ids).collect();
        writeln!(about, "shared_definitions_with_a\t{shared:?}")?;
    }
    dir.write("suite.tsv", &about)?;
    dir.write("origin.tsv", &chosen.origin)?;
    let source = format!("06-v2/{label}");
    let (verdict, runs) = compare(
        &source,
        &chosen.vocabulary,
        &training.library,
        &plan,
        &s,
        &dir,
    )?;
    let links = if runs.len() > 1 {
        "[Arms](summary.tsv) · [Groups](groups.tsv) · [Progress](milestones.tsv) · [Equal candidates](fixed.tsv) · [By shape score](scores.tsv) · [Cost](accounting.tsv)"
    } else {
        "The comparison between arms did not run."
    };
    dir.write("index.md", &format!("# Experiment 06 v2 · suite {label}\n\nVerdict: **{}**. See [the conditions](decision.tsv), [stop checks](checks.tsv) and [pool counts](counts.tsv).\n\n{links}\n", verdict.name()))?;
    dir.write("COMPLETE", "")?;
    println!("suite {label} complete. Results stay in {}", path.display());
    Ok(())
}

/// Use the key baseline and random arms only. Learned and frequent orders
/// enter the separation check, which needs no proof search.
fn calibrate(root: &Path, path: &Path, replay: bool) -> Result<()> {
    let (plan, mut s) = (Plan::load()?, Settings::load()?);
    let training = Training::load(root)?;
    let dir = Output::root(path, replay)?;
    configure(&dir)?;
    dir.write("vocabulary.tsv", &training.vocabulary)?;
    let pool = Pool::build(&training.defs, &plan)?;
    let ctx = context(
        "06-v2/old",
        &training.vocabulary,
        &training.defs,
        &pool,
        &training.library,
    );
    let (split, mut arms, pass) = prepare(&ctx, &s, &dir)?;
    print!("{}", fs::read_to_string(path.join("checks.tsv"))?);
    if !pass {
        return Err("the orders do not separate on the old pool. Revise the protocol".into());
    }
    arms.retain(|a| matches!(shapes::kind(&a.name), "key" | "random"));
    let shared = shared_stage(&ctx, &split, &plan, &s, &dir)?;
    println!(
        "shared stage: {} candidates, {} expansions, {} checked, {}, {:.1}s",
        shared.events.len(),
        shared.spent(),
        shared.proofs.len(),
        shared.stop.name(),
        shared.elapsed.as_secs_f64()
    );
    if shared.stop != Stop::Finished {
        return Err("the shared stage does not fit its budget. Revise the protocol".into());
    }
    s.measured = 500_000;
    let mut text = String::from("budget\ttwice_median_random_candidates\taccepted\n");
    loop {
        let round = dir.sub(&format!("budget-{}", s.measured))?;
        let runs = stage::run_all(
            &ctx,
            &arms,
            &shared.proofs,
            limits(&plan, &s, s.measured),
            &round,
        )?;
        let taken: Vec<_> = runs[1..].iter().map(|r| r.events.len()).collect();
        let median = outcome::twice_median(&taken);
        let accepted = median >= 2 * s.median_taken;
        writeln!(text, "{}\t{median}\t{accepted}", s.measured)?;
        let slowest = runs.iter().map(|r| r.elapsed).max().unwrap_or_default();
        println!(
            "budget {}: random arms took {} to {} candidates, median {}, slowest arm {:.1}s",
            s.measured,
            taken.iter().min().ok_or("no arms")?,
            taken.iter().max().ok_or("no arms")?,
            median as f64 / 2.0,
            slowest.as_secs_f64()
        );
        if accepted {
            let scores = outcome::scores(
                &ctx,
                &split,
                &shared,
                &runs,
                s.measured,
                s.min_taken,
                &round,
            )?;
            dir.write("summary.tsv", &outcome::summary(&shared, &runs, &scores)?)?;
            let all = std::iter::once(&shared).chain(&runs);
            dir.write("theorems.tsv", &outcome::theorems(&ctx, all)?)?;
            let values: Vec<_> = scores[1..].iter().map(|x| x.primary()).collect();
            let (low, high) = (
                *values.iter().min().ok_or("no arms")?,
                *values.iter().max().ok_or("no arms")?,
            );
            println!(
                "primary: key {}, random {low} to {high}, median {}",
                scores[0].primary(),
                outcome::twice_median(&values) as f64 / 2.0
            );
            println!("calibrated budget: {}", s.measured);
            dir.write("fixed.tsv", &outcome::fixed(&runs, &scores, s.min_taken)?)?;
            println!("inconclusive as a suite: {}", outcome::unusable(&runs, &s));
            println!("spread below 1%: {}", (high - low) * 100 < low);
            break;
        }
        s.measured *= 2;
        if s.measured > s.max_measured {
            return Err("the largest budget covers too few candidates. Revise the protocol".into());
        }
    }
    dir.write("calibration.tsv", &text)?;
    dir.write("COMPLETE", "")
}

fn main() -> Result<()> {
    let mut args: Vec<_> = std::env::args().skip(1).collect();
    let replay = args.first().is_some_and(|a| a == "--replay");
    if replay {
        args.remove(0);
    }
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["calibrate", root, out] => calibrate(Path::new(root), Path::new(out), replay),
        ["suite-a", root, out] => suite(Path::new(root), Path::new(out), false, replay),
        ["suite-b", root, out, first, evidence] => {
            unlock(Path::new(first), Path::new(evidence))?;
            suite(Path::new(root), Path::new(out), true, replay)
        }
        _ => Err("usage: experiment06v2 [--replay] calibrate RUN05 OUT | [--replay] suite-a RUN05 OUT | [--replay] suite-b RUN05 OUT SUITE_A CHECK_A".into()),
    }
}
