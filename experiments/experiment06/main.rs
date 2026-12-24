//! Compare orderings of one candidate pool under equal proof budgets. The
//! Experiment 04 search and checker are used unchanged.
#[allow(dead_code)]
#[path = "../experiment05/archive.rs"]
mod archive;
mod arm;
#[path = "../experiment04/checker.rs"]
mod checker;
#[allow(dead_code)]
#[path = "../experiment04/input.rs"]
mod input;
#[allow(dead_code)]
#[path = "../experiment05/language.rs"]
mod language;
mod order;
#[allow(dead_code)]
#[path = "../experiment05/pattern.rs"]
mod pattern;
mod plan;
mod pool;
mod report;
#[allow(dead_code)]
#[path = "../experiment04/search.rs"]
mod search;
mod select;
#[allow(dead_code)]
#[path = "../experiment04/syntax.rs"]
mod syntax;
mod templates;
#[cfg(test)]
mod tests;

use arm::{Context, Run, Stop};
use plan::Plan;
use pool::Pool;
use report::Verdict;
use std::collections::BTreeSet;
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

/// The eight training operations and the templates learned from them.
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
    fn select(&self, plan: &Plan) -> Result<select::Selection> {
        select::select(plan, &self.defs, &pool::build_arena(&self.defs)?)
    }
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

fn describe(ctx: &Context, dir: &Output) -> Result<()> {
    let p = ctx.pool;
    dir.write("counts.tsv", &format!(
        "stage\tcount\nterms\t{}\nincomplete_terms\t{}\nraw_pairs\t{}\ndistinct\t{}\nsingle_unfolds\t{}\ncandidates\t{}\nstrata\t{}\n",
        p.terms, p.incomplete, p.raw_pairs, p.distinct, p.unfolds, p.candidates.len(), p.strata.len()
    ))?;
    let mut text = String::from("template\tsupport\tpattern\n");
    for (i, t) in ctx.library.templates.iter().enumerate() {
        writeln!(text, "{i}\t{}\t{}", t.support, t.name)?;
    }
    dir.write("templates.tsv", &text)?;
    let mut text = String::from("stratum\tsize\tshape\n");
    for (i, (size, shape)) in p.strata.iter().enumerate() {
        writeln!(text, "{i}\t{size}\t{shape}")?;
    }
    dir.write("strata.tsv", &text)?;
    let mut text = String::from("candidate\tsize\tstratum\tsupport\ttemplate\tlhs\trhs\n");
    for (i, (c, m)) in p.candidates.iter().zip(&ctx.matches).enumerate() {
        let support = m.map_or(0, |t| ctx.library.templates[t].support);
        let template = m.map_or("-".into(), |t| t.to_string());
        writeln!(
            text,
            "{i}\t{}\t{}\t{support}\t{template}\t{}\t{}",
            c.size, c.stratum, c.equation.0, c.equation.1
        )?;
    }
    dir.write("pool.tsv", &text)
}

/// Run every arm on one vocabulary. Return each arm for timing reports.
fn compare(
    label: &str,
    vocabulary: &str,
    library: &Library,
    plan: &Plan,
    dir: &Output,
) -> Result<(Verdict, Vec<Run>)> {
    let defs = definitions(vocabulary)?;
    dir.write("vocabulary.tsv", vocabulary)?;
    let pool = Pool::build(&defs, plan)?;
    let ctx = context(label, vocabulary, &defs, &pool, library);
    describe(&ctx, dir)?;
    let support = ctx.support();
    let arms = order::arms(&pool, &support, plan);
    order::validate(&pool, &arms)?;
    let mut text = String::from("arm\torder_fnv1a\n");
    for a in &arms {
        let ids: Vec<_> = a.order.iter().map(usize::to_string).collect();
        let hash = archive::fingerprint(ids.join("\n").as_bytes());
        writeln!(text, "{}\t{hash:016x}", a.name)?;
    }
    dir.write("orders.tsv", &text)?;
    if !report::checks(
        dir,
        &order::stop_checks(&support, &pool.sizes(), &arms, plan),
    )? {
        dir.write(
            "decision.tsv",
            &format!(
                "condition\tresult\nverdict\t{}\n",
                Verdict::Uninformative.name()
            ),
        )?;
        return Ok((Verdict::Uninformative, vec![]));
    }
    let runs = arm::run_all(&ctx, &arms, plan, &dir.sub("arms")?)?;
    let verdict = report::write(&ctx, &runs, plan, dir)?;
    Ok((verdict, runs))
}

fn configure(dir: &Output) -> Result<()> {
    dir.write("config.tsv", plan::TEXT)?;
    dir.write("frozen-05.tsv", templates::FROZEN)
}

/// Suite B opens only after a positive suite A passes the independent check.
fn unlock(first: &Path, evidence: &Path) -> Result<()> {
    input::complete(first)?;
    let decision = fs::read_to_string(first.join("decision.tsv"))?;
    if !decision.lines().any(|l| l == "verdict\thelps") {
        return Err("suite B stays sealed: suite A does not meet the decision rule".into());
    }
    if fs::read_to_string(first.join("config.tsv"))? != plan::TEXT
        || fs::read_to_string(first.join("suite.tsv"))?.lines().nth(1) != Some("suite\tA")
    {
        return Err("suite B stays sealed: wrong suite A run".into());
    }
    let hash = archive::fingerprint(&fs::read(first.join("theorems.tsv"))?);
    let defs = archive::fingerprint(&fs::read(first.join("vocabulary.tsv"))?);
    let report = fs::read_to_string(evidence)?;
    let mut lines = report.lines();
    if lines.next() != Some("status\tpass")
        || lines.next() != Some(&format!("theorems\t{hash:016x}"))
        || lines.next() != Some(&format!("vocabulary\t{defs:016x}"))
    {
        return Err("suite B stays sealed: independent check missing or failed".into());
    }
    Ok(())
}

fn suite(root: &Path, path: &Path, first: Option<&Path>, replay: bool) -> Result<()> {
    let plan = Plan::load()?;
    if !plan.frozen {
        return Err("settings are not frozen, so no suite may be opened".into());
    }
    let training = Training::load(root)?;
    let selection = training.select(&plan)?;
    let chosen = selection.suite(first.is_some(), plan.operations)?;
    let dir = Output::root(path, replay)?;
    configure(&dir)?;
    let label = if first.is_some() { "B" } else { "A" };
    let mut about = format!("key\tvalue\nsuite\t{label}\n");
    writeln!(about, "eligible_operations\t{}", selection.operations)?;
    writeln!(about, "families\t{}", selection.families)?;
    writeln!(about, "definitions\t{}", chosen.archive_ids.len())?;
    if first.is_some() {
        let other = selection.suite(false, plan.operations)?.archive_ids;
        let shared: BTreeSet<_> = other.intersection(&chosen.archive_ids).collect();
        writeln!(about, "shared_with_a\t{shared:?}")?;
    }
    dir.write("suite.tsv", &about)?;
    dir.write("origin.tsv", &chosen.origin)?;
    let (verdict, runs) = compare(
        &format!("06-v1/{label}"),
        &chosen.vocabulary,
        &training.library,
        &plan,
        &dir,
    )?;
    let evidence = if verdict == Verdict::Uninformative {
        "A stop check failed, so no proof search ran."
    } else {
        "[Arms](summary.tsv) · [Progress](milestones.tsv) · [Control ranges](ranges.tsv) · [Training cost](accounting.tsv) · [Checked equations](theorems.tsv)"
    };
    dir.write("index.md", &format!("# Experiment 06 · suite {label}\n\nVerdict: **{}**. See [the conditions](decision.tsv), [stop checks](checks.tsv) and [pool counts](counts.tsv).\n\n{evidence}\n\nEach directory under `arms/` holds the ordered events, certificates, dependencies and instance relations of one arm.\n", verdict.name()))?;
    dir.write("COMPLETE", "")?;
    println!("suite {label} complete. Results stay in {}", path.display());
    for r in &runs {
        println!("{}\t{:.1}s", r.name, r.elapsed.as_secs_f64());
    }
    Ok(())
}

/// May this budget stand? Both calibration arms must leave room in the pool.
fn acceptable(stop: Stop, taken: usize, pool: usize) -> bool {
    stop == Stop::Expansions && 2 * taken <= pool
}

/// Halve the budget until the size baseline and one uniform control fit. Only
/// the candidate count, cost and stop reason of the uniform arm are reported.
fn calibrate(root: &Path, path: &Path, replay: bool) -> Result<()> {
    let mut plan = Plan::load()?;
    let training = Training::load(root)?;
    let dir = Output::root(path, replay)?;
    configure(&dir)?;
    dir.write("vocabulary.tsv", &training.vocabulary)?;
    let pool = Pool::build(&training.defs, &plan)?;
    let n = pool.candidates.len();
    println!(
        "old pool: {} raw pairs, {} distinct, {} single unfolds, {n} candidates",
        pool.raw_pairs, pool.distinct, pool.unfolds
    );
    // An empty library keeps the learned order out of calibration entirely.
    let library = Library::default();
    let ctx = context(
        "06-v1/old",
        &training.vocabulary,
        &training.defs,
        &pool,
        &library,
    );
    describe(&ctx, &dir)?;
    let arms = [order::size(&pool), order::uniform(n, 0)];
    order::validate(&pool, &arms)?;
    plan.budget = 1_000_000;
    let mut text = String::from("budget\tarm\tcandidates\texpansions\tstop\tacceptable\n");
    loop {
        let round = dir.sub(&format!("budget-{}", plan.budget))?;
        let runs = arm::run_all(&ctx, &arms, &plan, &round)?;
        let mut pass = true;
        for r in &runs {
            let ok = acceptable(r.stop, r.events.len(), n);
            pass &= ok;
            let row = format!(
                "{}\t{}\t{}\t{}\t{}\t{ok}",
                plan.budget,
                r.name,
                r.events.len(),
                r.spent(),
                r.stop.name()
            );
            println!("{row}\t{:.1}s", r.elapsed.as_secs_f64());
            writeln!(text, "{row}")?;
        }
        if pass {
            if runs.iter().any(|r| r.events.len() < plan.min_candidates) {
                return Err("budget covers too few candidates. Revise the protocol".into());
            }
            let score = report::score(&ctx, &runs[0], &plan, &round)?;
            if score.inconclusive {
                return Err("baseline barely reaches the largest size. Revise the protocol".into());
            }
            dir.write("size.tsv", &report::summary(&runs[..1], &[score])?)?;
            dir.write("theorems.tsv", &report::theorems(&ctx, &runs[..1])?)?;
            break;
        }
        plan.budget /= 2;
    }
    dir.write("calibration.tsv", &text)?;
    dir.write("COMPLETE", "")?;
    println!("calibrated budget: {}", plan.budget);
    Ok(())
}

fn main() -> Result<()> {
    let mut args: Vec<_> = std::env::args().skip(1).collect();
    let replay = args.first().is_some_and(|a| a == "--replay");
    if replay {
        args.remove(0);
    }
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        // Aggregate totals only. Nothing identifies an operation.
        ["count", root] if !replay => {
            let s = Training::load(Path::new(root))?.select(&Plan::load()?)?;
            println!("{} operations in {} families", s.operations, s.families);
            Ok(())
        }
        ["calibrate", root, out] => calibrate(Path::new(root), Path::new(out), replay),
        ["suite-a", root, out] => suite(Path::new(root), Path::new(out), None, replay),
        ["suite-b", root, out, first, evidence] => {
            unlock(Path::new(first), Path::new(evidence))?;
            suite(Path::new(root), Path::new(out), Some(Path::new(first)), replay)
        }
        _ => Err("usage: experiment06 count RUN05 | [--replay] calibrate RUN05 OUT | [--replay] suite-a RUN05 OUT | [--replay] suite-b RUN05 OUT SUITE_A CHECK_A".into()),
    }
}
