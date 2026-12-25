//! Experiment 07. Does a loop that keeps its own building blocks climb or
//! stall? This stage runs only the hand-picked ceiling and two random arms.
mod climb;
mod landmarks;
mod search;
#[cfg(test)]
mod tests;

use climb::{climb, Climb, Rule, Settings};
use landmarks::{Group, PANEL};
use search::Fail;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

const PLAN: &str = include_str!("plan.tsv");

/// Building blocks a person would choose, most wanted first.
const HAND: &[&str] = &[
    "addition",
    "truncated_subtraction",
    "multiplication",
    "zero_test",
    "less_than",
    "triangular",
    "keep_below",
    "triangular_plus",
    "remainder",
    "maximum",
    "divisibility",
    "divides_next",
    "quotient",
    "absolute_difference",
    "equality",
    "predecessor",
    "minimum",
    "floor_of_half",
];

fn report(name: &str, c: &Climb, s: &Settings, out: &Path) -> Result<(), Fail> {
    let dir = out.join(name);
    fs::create_dir(&dir)?;
    let mut rounds = String::from(
        "round\tdefinitions\tcomplete_cost\tfailed\tnew_behaviors\tnew_ground\tusing_latest\tnew_named\n",
    );
    let hits = c.references(s);
    let reached: Vec<usize> = PANEL
        .iter()
        .zip(&hits)
        .filter(|(p, _)| p.group != Group::Helper)
        .filter_map(|(_, h)| h.as_ref().map(|h| h.0))
        .collect();
    for (i, r) in c.rounds.iter().enumerate() {
        let label = i + 1;
        let failed = r.outputs.iter().filter(|o| o.is_none()).count();
        writeln!(
            rounds,
            "{label}\t{}\t{}\t{failed}\t{}\t{}\t{}\t{}",
            r.found.emitted.len(),
            r.found.complete,
            r.fresh.len(),
            r.ground,
            r.on_latest,
            reached.iter().filter(|&&n| n == label).count()
        )?;
    }
    fs::write(dir.join("rounds.tsv"), &rounds)?;
    let mut kept = String::from("after_round\tcost\tname\tdefinition\toutputs\n");
    for k in &c.kept {
        writeln!(
            kept,
            "{}\t{}\t{}\t{}\t{:?}",
            k.round, k.cost, k.note, k.definition, k.outputs
        )?;
    }
    fs::write(dir.join("kept.tsv"), &kept)?;
    let mut table = String::from("function\tgroup\tround\tdefinition\n");
    for (p, hit) in PANEL.iter().zip(&hits) {
        let (n, text) = hit
            .clone()
            .map_or(("-".into(), String::new()), |(n, t)| (n.to_string(), t));
        writeln!(table, "{}\t{:?}\t{n}\t{text}", p.name, p.group)?;
    }
    fs::write(dir.join("references.tsv"), &table)?;
    let count = |f: &dyn Fn(&landmarks::Reference) -> bool| {
        PANEL
            .iter()
            .zip(&hits)
            .filter(|(p, h)| f(p) && h.is_some())
            .count()
    };
    let stall = climb::stall(&reached, s.rounds)
        .map_or("still climbing".into(), |n| format!("stalls at round {n}"));
    println!(
        "== {name}: {stall}, landmarks {} of 15, basic {} of 13\n{rounds}",
        count(&|p| p.is_landmark()),
        count(&|p| p.group == Group::Basic)
    );
    Ok(())
}

fn main() -> Result<(), Fail> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let ["calibrate", out, changes @ ..] = args.as_slice() else {
        return Err("usage: experiment07 calibrate OUT [key=value ...]".into());
    };
    let s = Settings::parse(PLAN, changes)?;
    if s.frozen {
        return Err("calibration ends when the settings are frozen".into());
    }
    let out = Path::new(out);
    fs::create_dir(out)?;
    fs::write(out.join("config.txt"), format!("{s:#?}\n"))?;
    let plain = search::search(&search::arena(), &[], s.budget * s.rounds)?;
    println!("plain search completed cost {}", plain.complete);
    let known = climb::behaviors(&plain, &s);
    drop(plain);
    // Calibration seeds, never used by the experiment's own random arms.
    let arms = [
        ("hand", Rule::Hand(HAND)),
        ("random-9000", Rule::Random(9000)),
        ("random-9001", Rule::Random(9001)),
    ];
    for (name, rule) in arms {
        report(name, &climb(&rule, &known, &s)?, &s, out)?;
    }
    fs::write(out.join("COMPLETE"), "")?;
    Ok(())
}
