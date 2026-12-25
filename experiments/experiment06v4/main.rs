//! Version 4 compares arms while the templates still rank shapes. Suite A
//! serves only as a development check. Suite B is the single test.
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
#[allow(dead_code)]
#[path = "../experiment06v2/outcome.rs"]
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
#[path = "../experiment06v3/results.rs"]
mod results;
#[allow(dead_code)]
#[path = "../experiment04/search.rs"]
mod search;
#[allow(dead_code)]
#[path = "../experiment06/select.rs"]
mod select;
mod settings;
#[path = "../experiment06v2/shapes.rs"]
mod shapes;
#[path = "../experiment06v2/stage.rs"]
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

/// Candidates of matched shapes in the first pass. Learned arms take exactly
/// these before any other candidate.
fn supply(split: &Split, quota: usize) -> usize {
    let matched = split.shapes.iter().filter(|x| x.score > 0);
    matched.map(|x| x.members.len().min(quota)).sum()
}

/// Descriptive only: when each learned arm finished those candidates.
fn supply_report(runs: &[Run], supply: usize) -> Result<String> {
    let mut text = String::from("arm\tavailable\ttaken\texpansions_when_finished\n");
    for r in runs.iter().filter(|r| shapes::kind(&r.name) == "learned") {
        let done = supply.checked_sub(1).and_then(|i| r.events.get(i));
        let cost = done.map_or("-".into(), |e| e.spent.to_string());
        let taken = r.events.len().min(supply);
        writeln!(text, "{}\t{supply}\t{taken}\t{cost}", r.name)?;
    }
    Ok(text)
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
    let mut checks = shapes::stop_checks(&split, &arms, s);
    let supply = supply(&split, s.quota);
    checks.push(order::Check {
        name: "matched_first_pass".into(),
        value: supply,
        limit: format!("at least {}", s.supply),
        pass: supply >= s.supply,
    });
    let pass = report::checks(dir, &checks)?;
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
    let (random, rest): (Vec<_>, Vec<_>) = arms
        .into_iter()
        .partition(|a| shapes::kind(&a.name) == "random");
    let Some(found) = budget(&ctx, &random, &shared, plan, s, dir)? else {
        let runs = [&shared].into_iter();
        dir.write("theorems.tsv", &outcome::theorems(&ctx, runs)?)?;
        return Ok((verdict_only(dir, Verdict::Inconclusive)?, vec![shared]));
    };
    // Learned, frequent and key arms start only after the budget is fixed.
    let limit = limits(plan, s, found.budget);
    let mut runs = stage::run_all(&ctx, &rest, &shared.proofs, limit, &found.dir)?;
    runs.extend(found.runs);
    let scores = outcome::scores(
        &ctx,
        &split,
        &shared,
        &runs,
        found.budget,
        s.min_taken,
        &found.dir,
    )?;
    let verdict = results::write(&shared, &runs, &scores, found.budget, s, dir)?;
    dir.write(
        "supply.tsv",
        &supply_report(&runs, supply(&split, s.quota))?,
    )?;
    let all = std::iter::once(&shared).chain(&runs);
    dir.write("theorems.tsv", &outcome::theorems(&ctx, all)?)?;
    Ok((verdict, runs))
}

/// Printed only. Elapsed time never enters a deterministic file.
fn slowest(runs: &[Run]) -> f64 {
    let times = runs.iter().map(|r| r.elapsed);
    times.max().unwrap_or_default().as_secs_f64()
}

struct Budget {
    budget: usize,
    runs: Vec<Run>,
    dir: Output,
}

/// Double the budget until the median random arm takes enough candidates.
/// Only candidate counts enter the rule. Later rounds do not reuse earlier
/// proofs, so the accepted runs equal a single run at that budget.
fn budget(
    ctx: &Context,
    random: &[Arm],
    shared: &Run,
    plan: &Plan,
    s: &Settings,
    dir: &Output,
) -> Result<Option<Budget>> {
    let mut text = String::from("budget\tmin\ttwice_median\tmax\trequired_median\taccepted\n");
    let mut budget = s.measured;
    let mut found = None;
    while budget <= s.max_measured {
        let round = dir.sub(&format!("budget-{budget}"))?;
        let limit = limits(plan, s, budget);
        let runs = stage::run_all(ctx, random, &shared.proofs, limit, &round)?;
        let taken: Vec<_> = runs.iter().map(|r| r.events.len()).collect();
        let median = outcome::twice_median(&taken);
        let accepted = median >= 2 * s.median_taken;
        writeln!(
            text,
            "{budget}\t{}\t{median}\t{}\t{}\t{accepted}",
            taken.iter().min().ok_or("no random arms")?,
            taken.iter().max().ok_or("no random arms")?,
            s.median_taken
        )?;
        if accepted {
            found = Some(Budget {
                budget,
                runs,
                dir: round,
            });
            break;
        }
        budget *= 2;
    }
    dir.write("budget.tsv", &text)?;
    Ok(found)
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

fn suite(root: &Path, path: &Path, second: bool, replay: bool) -> Result<()> {
    let (plan, s) = (Plan::load()?, Settings::load()?);
    if second && !s.frozen {
        return Err("version 4 settings are not frozen, so suite B stays sealed".into());
    }
    let training = Training::load(root)?;
    let selection = select::select(&plan, &training.defs, &pool::build_arena(&training.defs)?)?;
    let chosen = selection.suite(second, plan.operations)?;
    let label = if second { "B" } else { "A-development" };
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
    let source = format!("06-v4/{label}");
    let (verdict, runs) = compare(
        &source,
        &chosen.vocabulary,
        &training.library,
        &plan,
        &s,
        &dir,
    )?;
    let links = if runs.len() > 1 {
        "[Arms](summary.tsv) · [Groups](groups.tsv) · [Progress](milestones.tsv) · [Equal candidates](fixed.tsv) · [By shape score](scores.tsv) · [Cost](accounting.tsv) · [Budget rounds](budget.tsv) · [Template supply](supply.tsv)"
    } else {
        "The comparison between arms did not run."
    };
    dir.write("index.md", &format!("# Experiment 06 v4 · suite {label}\n\nVerdict: **{}**. See [the conditions](decision.tsv), [stop checks](checks.tsv) and [pool counts](counts.tsv).\n\n{links}\n", verdict.name()))?;
    dir.write("COMPLETE", "")?;
    println!("suite {label} complete. Results stay in {}", path.display());
    println!("slowest arm: {:.1}s", slowest(&runs));
    Ok(())
}

/// Exercise every stage on the old operations except proof search in learned
/// and frequent order, because the templates came from those operations.
fn rehearse(root: &Path, path: &Path, replay: bool) -> Result<()> {
    let (plan, s) = (Plan::load()?, Settings::load()?);
    let training = Training::load(root)?;
    let dir = Output::root(path, replay)?;
    configure(&dir)?;
    dir.write("vocabulary.tsv", &training.vocabulary)?;
    let pool = Pool::build(&training.defs, &plan)?;
    let ctx = context(
        "06-v4/old",
        &training.vocabulary,
        &training.defs,
        &pool,
        &training.library,
    );
    let (split, arms, pass) = prepare(&ctx, &s, &dir)?;
    if !pass {
        return Err("the orders do not separate on the old pool. Revise the protocol".into());
    }
    let shared = shared_stage(&ctx, &split, &plan, &s, &dir)?;
    if shared.stop != Stop::Finished {
        return Err("the shared stage does not finish. Revise the protocol".into());
    }
    let of = |kind: &str| -> Vec<Arm> {
        arms.iter()
            .filter(|a| shapes::kind(&a.name) == kind)
            .map(|a| Arm {
                name: a.name.clone(),
                order: a.order.clone(),
            })
            .collect()
    };
    let found = budget(&ctx, &of("random"), &shared, &plan, &s, &dir)?
        .ok_or("no allowed budget is large enough. Revise the protocol")?;
    let limit = limits(&plan, &s, found.budget);
    let mut runs = stage::run_all(&ctx, &of("key"), &shared.proofs, limit, &found.dir)?;
    runs.extend(found.runs);
    let scores = outcome::scores(
        &ctx,
        &split,
        &shared,
        &runs,
        found.budget,
        s.min_taken,
        &found.dir,
    )?;
    dir.write("summary.tsv", &outcome::summary(&shared, &runs, &scores)?)?;
    let all = std::iter::once(&shared).chain(&runs);
    dir.write("theorems.tsv", &outcome::theorems(&ctx, all)?)?;
    dir.write("COMPLETE", "")?;
    print!("{}", fs::read_to_string(path.join("budget.tsv"))?);
    println!("slowest arm: {:.1}s", slowest(&runs));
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
        ["rehearse", root, out] => rehearse(Path::new(root), Path::new(out), replay),
        ["develop", root, out] => suite(Path::new(root), Path::new(out), false, replay),
        ["suite-b", root, out] => suite(Path::new(root), Path::new(out), true, replay),
        _ => Err("usage: experiment06v4 [--replay] rehearse RUN05 OUT | [--replay] develop RUN05 OUT | [--replay] suite-b RUN05 OUT".into()),
    }
}
