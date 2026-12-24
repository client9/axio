//! Reports for version 3. Measures and conditions are those of version 2.
use super::{
    outcome::{self, twice_median, Score},
    report::Verdict,
    settings::Settings,
    shapes::kind,
    stage::{Run, Stop},
    Output, Result,
};
use std::fmt::Write;

const PERCENT: [usize; 4] = [10, 25, 50, 100];

/// An arm that did not stop on its budget had no equal chance. An arm that
/// took few candidates did, and its result stands. The budget rule already
/// guarantees enough candidates in the median random arm.
pub fn cut_short(runs: &[Run]) -> bool {
    runs.iter().any(|r| r.stop != Stop::Expansions)
}

pub fn write(
    shared: &Run,
    runs: &[Run],
    scores: &[Score],
    budget: usize,
    s: &Settings,
    dir: &Output,
) -> Result<Verdict> {
    dir.write("summary.tsv", &outcome::summary(shared, runs, scores)?)?;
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
    dir.write("fixed.tsv", &outcome::fixed(runs, scores, s.min_taken)?)?;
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
    // Budgets double from the first, so the rejected ones sum to a difference.
    let random = runs.iter().filter(|r| kind(&r.name) == "random").count();
    let mut text = String::from("stage\texpansions\n");
    for (stage, cost) in [
        ("shared", shared.spent()),
        ("measured_per_arm", budget),
        ("rejected_budget_rounds", (budget - s.measured) * random),
        ("training_in_full", s.training),
        ("training_over_two_suites", s.training.div_ceil(2)),
    ] {
        writeln!(text, "{stage}\t{cost}")?;
    }
    dir.write("accounting.tsv", &text)?;
    let named: Vec<_> = runs
        .iter()
        .zip(scores)
        .map(|(r, x)| (r.name.clone(), x.primary()))
        .collect();
    let (verdict, conditions) = outcome::decide(&named, s.exceed, cut_short(runs));
    let mut text = String::from("condition\tresult\n");
    for (name, value) in conditions {
        writeln!(text, "{name}\t{value}")?;
    }
    writeln!(text, "verdict\t{}", verdict.name())?;
    dir.write("decision.tsv", &text)?;
    Ok(verdict)
}
