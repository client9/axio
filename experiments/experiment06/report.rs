//! Fixed outcome measures. No learned information enters the primary count.
use super::{
    arm::{Context, Run, Stop},
    order::{by_size, Check},
    plan::Plan,
    syntax::{Equation, Head, Term, WIDTH},
    Output, Result,
};
use std::collections::{BTreeSet, HashMap};
use std::fmt::Write;

const PERCENT: [usize; 4] = [10, 25, 50, 100];

fn bind<'a>(p: &Term, t: &'a Term, vars: &mut [Option<&'a Term>; WIDTH]) -> bool {
    if let Head::Var(i) = p.0 {
        return *vars[i].get_or_insert(t) == t;
    }
    p.0 == t.0 && p.1.iter().zip(&t.1).all(|(p, t)| bind(p, t, vars))
}

/// Does one substitution turn `general` into `eq`, in either orientation?
pub fn covers(general: &Equation, eq: &Equation) -> bool {
    [(&eq.0, &eq.1), (&eq.1, &eq.0)].iter().any(|(a, b)| {
        let mut vars = [None; WIDTH];
        bind(&general.0, a, &mut vars) && bind(&general.1, b, &mut vars)
    })
}

/// For each equation, the first one in the list that covers it. The earlier
/// of two mutual instances stays uncovered by the later one. An equation
/// counts within a prefix exactly when its cover lies outside the prefix.
pub fn first_cover(equations: &[&Equation]) -> Vec<Option<usize>> {
    let head = |t: &Term| (!matches!(t.0, Head::Var(_))).then_some(t.0);
    let mut index: HashMap<_, Vec<usize>> = HashMap::new();
    for (i, e) in equations.iter().enumerate() {
        index.entry((head(&e.0), head(&e.1))).or_default().push(i);
    }
    equations
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let mut keys = BTreeSet::new();
            let mut best: Option<usize> = None;
            for (a, b) in [(&e.0, &e.1), (&e.1, &e.0)] {
                for x in [None, head(a)] {
                    for y in [None, head(b)] {
                        if !keys.insert(format!("{x:?} {y:?}")) {
                            continue;
                        }
                        let found = index
                            .get(&(x, y))
                            .into_iter()
                            .flatten()
                            .copied()
                            .find(|&g| {
                                g != i
                                    && covers(equations[g], e)
                                    && (g < i || !covers(e, equations[g]))
                            });
                        best = match (best, found) {
                            (Some(a), Some(b)) => Some(a.min(b)),
                            (a, b) => a.or(b),
                        };
                    }
                }
            }
            best
        })
        .collect()
}

fn heads(t: &Term, set: &mut BTreeSet<usize>) {
    if let Head::Call(i) = t.0 {
        set.insert(i);
    }
    t.1.iter().for_each(|x| heads(x, set));
}

pub struct Milestone {
    pub taken: usize,
    pub checked: usize,
    pub primary: usize,
}

pub struct Score {
    pub milestones: Vec<Milestone>,
    pub operations: usize,
    /// Candidates taken, equations checked and primary equations at the
    /// largest size in the pool.
    pub largest: [usize; 3],
    pub inconclusive: bool,
}

impl Score {
    pub fn primary(&self) -> usize {
        self.milestones.last().map_or(0, |m| m.primary)
    }
}

pub fn score(ctx: &Context, run: &Run, plan: &Plan, dir: &Output) -> Result<Score> {
    let theorems: Vec<_> = run.theorems().collect();
    let equations: Vec<_> = theorems
        .iter()
        .map(|e| &ctx.pool.candidates[e.candidate].equation)
        .collect();
    let cover = first_cover(&equations);
    let mut log = String::from("theorem\tcandidate\tinstance_of\n");
    let mut operations = BTreeSet::new();
    for (i, c) in cover.iter().enumerate() {
        let text = c.map_or("-".into(), |c| c.to_string());
        writeln!(log, "{i}\t{}\t{text}", theorems[i].candidate)?;
        if c.is_none() {
            heads(&equations[i].0, &mut operations);
            heads(&equations[i].1, &mut operations);
        }
    }
    dir.path_in(&run.name).write("instances.tsv", &log)?;
    let sizes = ctx.pool.sizes();
    let largest = sizes.iter().max().copied().unwrap_or(0);
    let is_largest = |e: &&crate::arm::Event| sizes[e.candidate] == largest;
    let largest = [
        run.events.iter().filter(is_largest).count(),
        run.theorems().filter(is_largest).count(),
        theorems
            .iter()
            .zip(&cover)
            .filter(|(e, c)| c.is_none() && is_largest(e))
            .count(),
    ];
    let milestones = PERCENT
        .iter()
        .map(|p| {
            // An event counts once all of its cost fits.
            let within = |e: &crate::arm::Event| e.spent * 100 <= plan.budget * p;
            let checked = theorems.iter().take_while(|e| within(e)).count();
            Milestone {
                taken: run.events.iter().take_while(|e| within(e)).count(),
                checked,
                primary: cover[..checked]
                    .iter()
                    .filter(|c| !c.is_some_and(|g| g < checked))
                    .count(),
            }
        })
        .collect();
    Ok(Score {
        milestones,
        operations: operations.len(),
        largest,
        inconclusive: inconclusive(&run.name, run.stop, largest[0], plan),
    })
}

/// The secondary arm is descriptive and cannot void a suite. Arms in size
/// order must also reach far enough into the size where they differ.
pub fn inconclusive(name: &str, stop: Stop, largest: usize, plan: &Plan) -> bool {
    name != "support-first"
        && (stop != Stop::Expansions || (by_size(name) && largest < plan.min_largest))
}

pub fn summary(runs: &[Run], scores: &[Score]) -> Result<String> {
    let mut out = String::from("arm\tstop\tcandidates\texpansions\tevaluations\tchecker_nodes\ttemplate_matches\trefuted\tunknown\texhausted\ttruncated\tchecked\tprimary\toperations\tchecked_outside_templates\tfirst_proof_expansions\tmedian_proof_nodes\tlargest_proof_nodes\tlargest_size_candidates\tlargest_size_checked\tlargest_size_primary\n");
    for (r, s) in runs.iter().zip(scores) {
        let count = |status: &str| r.events.iter().filter(|e| e.status == status).count();
        let mut nodes: Vec<_> = r.theorems().map(|e| e.nodes).collect();
        nodes.sort_unstable();
        let show = |x: Option<usize>| x.map_or("-".into(), |x| x.to_string());
        writeln!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            r.name,
            r.stop.name(),
            r.events.len(),
            r.spent(),
            r.events.iter().map(|e| e.evaluations).sum::<usize>(),
            nodes.iter().sum::<usize>(),
            r.events.iter().filter(|e| e.matched).count(),
            count("refuted"),
            count("unknown"),
            count("exhausted"),
            count("truncated"),
            nodes.len(),
            s.primary(),
            s.operations,
            r.theorems().filter(|e| !e.matched).count(),
            show(r.theorems().next().map(|e| e.spent)),
            show(nodes.get(nodes.len() / 2).copied()),
            show(nodes.last().copied()),
            s.largest[0],
            s.largest[1],
            s.largest[2],
        )?;
    }
    Ok(out)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Helps,
    DoesNotHelp,
    Inconclusive,
    Uninformative,
}

impl Verdict {
    pub fn name(self) -> &'static str {
        match self {
            Self::Helps => "helps",
            Self::DoesNotHelp => "does_not_help",
            Self::Inconclusive => "inconclusive",
            Self::Uninformative => "uninformative",
        }
    }
}

/// Arms arrive in the order fixed by `order::arms`: size, learned, schedules.
/// Only these enter the conditions. Other arms are descriptive.
pub fn decide(names: &[String], scores: &[Score]) -> (Verdict, Vec<(&'static str, bool)>) {
    let (size, learned) = (&scores[0], &scores[1]);
    let schedules = names
        .iter()
        .zip(scores)
        .filter(|(n, _)| n.starts_with("schedule"));
    let conditions = vec![
        ("exceeds_size", learned.primary() > size.primary()),
        (
            "exceeds_schedules",
            schedules
                .into_iter()
                .all(|(_, s)| learned.primary() > s.primary()),
        ),
        ("operations", learned.operations >= size.operations),
    ];
    let verdict = if scores.iter().any(|s| s.inconclusive) {
        Verdict::Inconclusive
    } else if conditions.iter().all(|c| c.1) {
        Verdict::Helps
    } else {
        Verdict::DoesNotHelp
    };
    (verdict, conditions)
}

pub fn checks(dir: &Output, checks: &[Check]) -> Result<bool> {
    let mut out = String::from("check\tvalue\trequired\tpass\n");
    for c in checks {
        writeln!(out, "{}\t{}\t{}\t{}", c.name, c.value, c.limit, c.pass)?;
    }
    dir.write("checks.tsv", &out)?;
    Ok(checks.iter().all(|c| c.pass))
}

pub fn write(ctx: &Context, runs: &[Run], plan: &Plan, dir: &Output) -> Result<Verdict> {
    let arms = dir.path_in("arms");
    let scores = runs
        .iter()
        .map(|r| score(ctx, r, plan, &arms))
        .collect::<Result<Vec<_>>>()?;
    let names: Vec<_> = runs.iter().map(|r| r.name.clone()).collect();
    dir.write("summary.tsv", &summary(runs, &scores)?)?;
    let mut progress = String::from(
        "arm\tpercent\tcandidates\tchecked\tprimary\tlearned_minus_checked\tlearned_minus_primary\n",
    );
    for (name, s) in names.iter().zip(&scores) {
        for (k, m) in s.milestones.iter().enumerate() {
            let guide = &scores[1].milestones[k];
            writeln!(
                progress,
                "{name}\t{}\t{}\t{}\t{}\t{}\t{}",
                PERCENT[k],
                m.taken,
                m.checked,
                m.primary,
                guide.checked as i64 - m.checked as i64,
                guide.primary as i64 - m.primary as i64
            )?;
        }
    }
    dir.write("milestones.tsv", &progress)?;
    let mut ranges = String::from("control\tpercent\tprimary_min\tprimary_max\tlearned\n");
    for control in ["schedule-", "uniform-"] {
        for (k, percent) in PERCENT.iter().enumerate() {
            let values: Vec<_> = names
                .iter()
                .zip(&scores)
                .filter(|(n, _)| n.starts_with(control) && *n != "schedule-ordered")
                .map(|(_, s)| s.milestones[k].primary)
                .collect();
            writeln!(
                ranges,
                "{control}random\t{percent}\t{}\t{}\t{}",
                values.iter().min().ok_or("no controls")?,
                values.iter().max().ok_or("no controls")?,
                scores[1].milestones[k].primary
            )?;
        }
    }
    dir.write("ranges.tsv", &ranges)?;
    let spent = runs[1].spent();
    let mut cost = String::from("arm\taccounting\texpansions\tprimary\n");
    writeln!(
        cost,
        "size\tsearch\t{}\t{}",
        runs[0].spent(),
        scores[0].primary()
    )?;
    for (name, extra) in [
        ("search", 0),
        ("training_in_full", plan.training),
        ("training_over_two_suites", plan.training.div_ceil(2)),
    ] {
        writeln!(
            cost,
            "learned\t{name}\t{}\t{}",
            spent + extra,
            scores[1].primary()
        )?;
    }
    dir.write("accounting.tsv", &cost)?;
    let (verdict, conditions) = decide(&names, &scores);
    let mut text = String::from("condition\tresult\n");
    for (name, value) in conditions {
        writeln!(text, "{name}\t{value}")?;
    }
    writeln!(text, "verdict\t{}", verdict.name())?;
    dir.write("decision.tsv", &text)?;
    dir.write("theorems.tsv", &theorems(ctx, runs)?)?;
    Ok(verdict)
}

/// Every checked equation once, as input for the independent evaluator.
pub fn theorems(ctx: &Context, runs: &[Run]) -> Result<String> {
    let ids: BTreeSet<_> = runs
        .iter()
        .flat_map(|r| r.theorems().map(|e| e.candidate))
        .collect();
    let mut out = String::from("candidate\tlhs\trhs\n");
    for id in ids {
        let eq = &ctx.pool.candidates[id].equation;
        writeln!(out, "{id}\t{}\t{}", eq.0, eq.1)?;
    }
    Ok(out)
}
