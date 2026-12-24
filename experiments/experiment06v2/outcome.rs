//! Version 2 measures and decision rule. Counts include the shared theorems.
use super::{
    arm::Context,
    report::{first_cover, Verdict},
    settings::Settings,
    shapes::{kind, Split},
    stage::{parallel, Run, Stop},
    syntax::{Head, Term},
    Output, Result,
};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write;

const PERCENT: [usize; 4] = [10, 25, 50, 100];

pub struct Score {
    /// Candidates, checked and primary equations at each milestone. The last
    /// two include the shared stage.
    pub milestones: Vec<[usize; 3]>,
    /// Shape score to candidates, checked and primary in the measured stage.
    pub by_score: BTreeMap<usize, [usize; 3]>,
    pub operations: usize,
    /// Checked and primary equations, with the shared stage, after a fixed
    /// number of candidates. Absent when the arm took fewer.
    pub fixed: Option<[usize; 2]>,
    instances: String,
}

impl Score {
    pub fn primary(&self) -> usize {
        self.milestones.last().map_or(0, |m| m[2])
    }
}

fn heads(t: &Term, set: &mut BTreeSet<usize>) {
    if let Head::Call(i) = t.0 {
        set.insert(i);
    }
    t.1.iter().for_each(|x| heads(x, set));
}

fn score(
    ctx: &Context,
    shared: &Run,
    run: &Run,
    shapes: &HashMap<usize, usize>,
    budget: usize,
    window: usize,
) -> Score {
    let own: Vec<_> = run.checked().collect();
    let ids: Vec<_> = shared
        .proofs
        .iter()
        .map(|p| p.candidate)
        .chain(own.iter().map(|e| e.candidate))
        .collect();
    let equations: Vec<_> = ids
        .iter()
        .map(|&i| &ctx.pool.candidates[i].equation)
        .collect();
    let cover = first_cover(&equations);
    let base = shared.proofs.len();
    let mut operations = BTreeSet::new();
    let mut instances = String::from("theorem\tcandidate\tinstance_of\n");
    for (i, c) in cover.iter().enumerate() {
        let text = c.map_or("-".into(), |c| c.to_string());
        instances.push_str(&format!("{i}\t{}\t{text}\n", ids[i]));
        if c.is_none() {
            heads(&equations[i].0, &mut operations);
            heads(&equations[i].1, &mut operations);
        }
    }
    let mut by_score: BTreeMap<usize, [usize; 3]> = BTreeMap::new();
    let mut theorem = base;
    for e in &run.events {
        let stratum = ctx.pool.candidates[e.candidate].stratum;
        let row = by_score.entry(shapes[&stratum]).or_default();
        row[0] += 1;
        if e.status == "checked" {
            row[1] += 1;
            row[2] += usize::from(cover[theorem].is_none());
            theorem += 1;
        }
    }
    let primary = |n: usize| {
        cover[..n]
            .iter()
            .filter(|c| !c.is_some_and(|g| g < n))
            .count()
    };
    let fixed = run.events.get(..window).map(|first| {
        let n = base + first.iter().filter(|e| e.status == "checked").count();
        [n, primary(n)]
    });
    let milestones = PERCENT
        .iter()
        .map(|p| {
            let within = |spent: usize| spent * 100 <= budget * p;
            let n = base + own.iter().take_while(|e| within(e.spent)).count();
            [
                run.events.iter().take_while(|e| within(e.spent)).count(),
                n,
                primary(n),
            ]
        })
        .collect();
    Score {
        milestones,
        by_score,
        operations: operations.len(),
        fixed,
        instances,
    }
}

/// Score every arm and write its instance relation beside its evidence.
pub fn scores(
    ctx: &Context,
    split: &Split,
    shared: &Run,
    runs: &[Run],
    budget: usize,
    window: usize,
    dir: &Output,
) -> Result<Vec<Score>> {
    let shapes: HashMap<_, _> = split.shapes.iter().map(|s| (s.stratum, s.score)).collect();
    let scores = parallel(runs.len(), |i| {
        Ok(score(ctx, shared, &runs[i], &shapes, budget, window))
    })?;
    for (r, s) in runs.iter().zip(&scores) {
        dir.path_in(&r.name).write("instances.tsv", &s.instances)?;
    }
    Ok(scores)
}

pub fn summary(shared: &Run, runs: &[Run], scores: &[Score]) -> Result<String> {
    let mut out = String::from("arm\tstop\tcandidates\texpansions\tevaluations\tchecker_nodes\trefuted\tunknown\texhausted\ttruncated\tchecked\tprimary_with_shared\toperations\tfirst_proof_expansions\tmedian_proof_nodes\tlargest_proof_nodes\n");
    let rows = std::iter::once((shared, None)).chain(runs.iter().zip(scores.iter().map(Some)));
    for (r, s) in rows {
        let count = |status: &str| r.events.iter().filter(|e| e.status == status).count();
        let mut nodes: Vec<_> = r.checked().map(|e| e.nodes).collect();
        nodes.sort_unstable();
        let show = |x: Option<usize>| x.map_or("-".into(), |x| x.to_string());
        writeln!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            r.name,
            r.stop.name(),
            r.events.len(),
            r.spent(),
            r.events.iter().map(|e| e.evaluations).sum::<usize>(),
            nodes.iter().sum::<usize>(),
            count("refuted"),
            count("unknown"),
            count("exhausted"),
            count("truncated"),
            nodes.len(),
            show(s.map(Score::primary)),
            show(s.map(|s| s.operations)),
            show(r.checked().next().map(|e| e.spent)),
            show(nodes.get(nodes.len() / 2).copied()),
            show(nodes.last().copied())
        )?;
    }
    Ok(out)
}

/// Twice the median, which stays an integer for an even count.
pub fn twice_median(values: &[usize]) -> usize {
    let mut v = values.to_vec();
    v.sort_unstable();
    match v.len() {
        0 => 0,
        n => v[(n - 1) / 2] + v[n / 2],
    }
}

/// `arms` pairs each name with its primary outcome.
pub fn decide(
    arms: &[(String, usize)],
    exceed: usize,
    inconclusive: bool,
) -> (Verdict, Vec<(&'static str, bool)>) {
    let of = |k: &str| -> Vec<usize> {
        arms.iter()
            .filter(|(n, _)| kind(n) == k)
            .map(|a| a.1)
            .collect()
    };
    let learned = twice_median(&of("learned"));
    let beaten = of("random").iter().filter(|&&r| learned > 2 * r).count();
    let conditions = vec![
        ("exceeds_random", beaten >= exceed),
        ("exceeds_frequent", learned > twice_median(&of("frequent"))),
        ("exceeds_key", learned > twice_median(&of("key"))),
    ];
    let verdict = if inconclusive {
        Verdict::Inconclusive
    } else if conditions.iter().all(|c| c.1) {
        Verdict::Helps
    } else {
        Verdict::DoesNotHelp
    };
    (verdict, conditions)
}

/// Every arm must stop on its budget. The median arm of each group must take
/// enough candidates, so one slow arm cannot void a suite.
pub fn inconclusive(arms: &[(&str, Stop, usize)], minimum: usize) -> bool {
    let mut taken: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (name, _, n) in arms {
        taken.entry(kind(name)).or_default().push(*n);
    }
    arms.iter().any(|a| a.1 != Stop::Expansions)
        || taken.values().any(|v| twice_median(v) < 2 * minimum)
}

pub fn unusable(runs: &[Run], s: &Settings) -> bool {
    let arms: Vec<_> = runs
        .iter()
        .map(|r| (r.name.as_str(), r.stop, r.events.len()))
        .collect();
    inconclusive(&arms, s.min_taken)
}

/// Descriptive only. Equal candidates separate yield from cheap proofs.
pub fn fixed(runs: &[Run], scores: &[Score], window: usize) -> Result<String> {
    let mut out = String::from("arm\tcandidates\tchecked\tprimary\texpansions\n");
    for (r, x) in runs.iter().zip(scores) {
        match x.fixed {
            Some([checked, primary]) => {
                let spent = r.events[..window].last().map_or(0, |e| e.spent);
                writeln!(out, "{}\t{window}\t{checked}\t{primary}\t{spent}", r.name)?;
            }
            None => writeln!(out, "{}\t{}\t-\t-\t-", r.name, r.events.len())?,
        }
    }
    Ok(out)
}

pub fn write(
    shared: &Run,
    runs: &[Run],
    scores: &[Score],
    s: &Settings,
    dir: &Output,
) -> Result<Verdict> {
    dir.write("summary.tsv", &summary(shared, runs, scores)?)?;
    let mut text = String::from("arm\tpercent\tcandidates\tchecked\tprimary\n");
    let mut parts = String::from("arm\tshape_score\tcandidates\tchecked\tprimary\n");
    for (r, x) in runs.iter().zip(scores) {
        for (p, [taken, checked, primary]) in PERCENT.iter().zip(&x.milestones) {
            writeln!(text, "{}\t{p}\t{taken}\t{checked}\t{primary}", r.name)?;
        }
        for (score, [taken, checked, primary]) in x.by_score.iter().rev() {
            writeln!(parts, "{}\t{score}\t{taken}\t{checked}\t{primary}", r.name)?;
        }
    }
    dir.write("milestones.tsv", &text)?;
    dir.write("fixed.tsv", &fixed(runs, scores, s.min_taken)?)?;
    dir.write("scores.tsv", &parts)?;
    let mut text = String::from("group\tpercent\truns\tmin\ttwice_median\tmax\n");
    for group in ["learned", "random", "frequent", "key"] {
        for (k, p) in PERCENT.iter().enumerate() {
            let v: Vec<_> = runs
                .iter()
                .zip(scores)
                .filter(|(r, _)| kind(&r.name) == group)
                .map(|(_, x)| x.milestones[k][2])
                .collect();
            writeln!(
                text,
                "{group}\t{p}\t{}\t{}\t{}\t{}",
                v.len(),
                v.iter().min().ok_or("missing group")?,
                twice_median(&v),
                v.iter().max().ok_or("missing group")?
            )?;
        }
    }
    dir.write("groups.tsv", &text)?;
    dir.write("accounting.tsv", &format!(
        "stage\texpansions\nshared\t{}\nmeasured\t{}\ntraining_in_full\t{}\ntraining_over_two_suites\t{}\n",
        shared.spent(), s.measured, s.training, s.training.div_ceil(2)
    ))?;
    let named: Vec<_> = runs
        .iter()
        .zip(scores)
        .map(|(r, x)| (r.name.clone(), x.primary()))
        .collect();
    let (verdict, conditions) = decide(&named, s.exceed, unusable(runs, s));
    let mut text = String::from("condition\tresult\n");
    for (name, value) in conditions {
        writeln!(text, "{name}\t{value}")?;
    }
    writeln!(text, "verdict\t{}", verdict.name())?;
    dir.write("decision.tsv", &text)?;
    Ok(verdict)
}

/// Every equation checked in either stage, once, for the second evaluator.
pub fn theorems<'a>(ctx: &Context, runs: impl Iterator<Item = &'a Run>) -> Result<String> {
    let ids: BTreeSet<_> = runs
        .flat_map(|r| r.proofs.iter().map(|p| p.candidate))
        .collect();
    let mut out = String::from("candidate\tlhs\trhs\n");
    for id in ids {
        let eq = &ctx.pool.candidates[id].equation;
        writeln!(out, "{id}\t{}\t{}", eq.0, eq.1)?;
    }
    Ok(out)
}
