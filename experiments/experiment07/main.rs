//! Experiment 07. Does a loop that keeps its own building blocks climb or
//! stall, and does the rule that chooses the blocks matter?
#[allow(dead_code)]
#[path = "../experiment04/checker.rs"]
mod checker;
mod climb;
mod landmarks;
mod laws;
#[allow(dead_code)]
#[path = "../experiment04/search.rs"]
mod prover;
mod search;
#[allow(dead_code)]
#[path = "../experiment04/syntax.rs"]
mod syntax;
#[cfg(test)]
mod tests;

use climb::{climb, Behavior, Climb, Rule, Settings};
use landmarks::{Group, PANEL};
use search::Fail;
use std::collections::HashSet;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

type Result<T> = std::result::Result<T, Fail>;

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

type Hits = Vec<Option<(usize, String)>>;

/// What the observer found in one arm.
#[derive(Clone, Debug, PartialEq)]
struct Outcome {
    name: String,
    landmarks: usize,
    basic: usize,
    stall: Option<usize>,
}

fn table(hits: &Hits) -> String {
    let mut out = String::from("function\tgroup\tround\tdefinition\n");
    for (p, hit) in PANEL.iter().zip(hits) {
        let (n, text) = match hit {
            Some((n, text)) => (n.to_string(), text.as_str()),
            None => ("-".into(), ""),
        };
        out += &format!("{}\t{:?}\t{n}\t{text}\n", p.name, p.group);
    }
    out
}

fn outcome(name: &str, hits: &Hits, rounds: usize) -> Outcome {
    let named = PANEL
        .iter()
        .zip(hits)
        .filter(|(p, _)| p.group != Group::Helper);
    let found: Vec<_> = named
        .filter_map(|(p, h)| h.as_ref().map(|h| (p, h.0)))
        .collect();
    let landmarks = found.iter().filter(|(p, _)| p.is_landmark()).count();
    let reached: Vec<_> = found.iter().map(|x| x.1).collect();
    Outcome {
        name: name.into(),
        landmarks,
        basic: found.len() - landmarks,
        stall: climb::stall(&reached, rounds),
    }
}

fn report(name: &str, c: &Climb, s: &Settings, out: &Path) -> Result<Outcome> {
    let dir = out.join(name);
    fs::create_dir(&dir)?;
    let hits = c.references(s)?;
    let mut rounds = String::from(
        "round\tdefinitions\tcomplete_cost\tfailed\tnew_behaviors\tnew_ground\tusing_latest\tnew_named\n",
    );
    for (i, r) in c.rounds.iter().enumerate() {
        let named = PANEL
            .iter()
            .zip(&hits)
            .filter(|(p, h)| p.group != Group::Helper && h.as_ref().is_some_and(|h| h.0 == i + 1));
        writeln!(
            rounds,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            i + 1,
            r.found.emitted.len(),
            r.found.complete,
            r.outputs.iter().filter(|o| o.is_none()).count(),
            r.fresh.len(),
            r.ground,
            r.on_latest,
            named.count()
        )?;
    }
    fs::write(dir.join("rounds.tsv"), &rounds)?;
    let mut kept = String::from("after_round\tcost\tname\tscore\tdefinition\toutputs\n");
    for k in &c.kept {
        let score = k.score.map_or("-".into(), |x| x.to_string());
        writeln!(
            kept,
            "{}\t{}\t{}\t{score}\t{}\t{:?}",
            k.round, k.cost, k.note, k.definition, k.outputs
        )?;
    }
    fs::write(dir.join("kept.tsv"), &kept)?;
    fs::write(dir.join("references.tsv"), table(&hits))?;
    for (file, text) in laws::archive(&c.library, &c.theorems) {
        fs::write(dir.join(file), text)?;
    }
    if c.expansions > 0 {
        fs::write(dir.join("scored.tsv"), &c.scored)?;
    }
    Ok(outcome(name, &hits, s.rounds))
}

/// The search without keeping: its behaviors, and its references if asked.
fn plain(s: &Settings, out: Option<&Path>) -> Result<(HashSet<Behavior>, Option<Outcome>)> {
    let found = search::search(&search::arena(), &[], s.budget * s.rounds)?;
    let outputs = search::observe(&found, s.grid, s.fuel);
    let seen = climb::behaviors(&found, &outputs, s);
    let Some(out) = out else {
        return Ok((seen, None));
    };
    let one = |p| Ok(climb::reference(p, &found, &outputs, s)?.map(|text| (1, text)));
    let hits: Hits = PANEL.iter().map(one).collect::<Result<_>>()?;
    let dir = out.join("no-keeping");
    fs::create_dir(&dir)?;
    fs::write(dir.join("references.tsv"), table(&hits))?;
    Ok((seen, Some(outcome("no-keeping", &hits, 1))))
}

/// Repeat a stalled round with more budget. Lists the named functions that
/// the arm had not reached before that round.
fn follow_up(
    c: &Climb,
    o: &Outcome,
    known: &HashSet<Behavior>,
    s: &Settings,
    out: &Path,
) -> Result<()> {
    let Some(n) = o.stall else { return Ok(()) };
    let before = c.references(s)?;
    let r = c.again(n, known, s)?;
    let mut hits: Hits = Vec::new();
    for (p, old) in PANEL.iter().zip(&before) {
        let new = p.group != Group::Helper && old.as_ref().is_none_or(|h| h.0 >= n);
        let hit = if new {
            climb::reference(p, &r.found, &r.outputs, s)?
        } else {
            None
        };
        hits.push(hit.map(|text| (n, text)));
    }
    fs::write(out.join(&o.name).join("follow-up.tsv"), table(&hits))?;
    Ok(())
}

/// The three planned answers. Ties count against the laws arm.
fn decide(
    laws: &Outcome,
    plain: usize,
    random: &[usize],
    exceed: usize,
) -> Vec<(&'static str, bool)> {
    let beaten = random.iter().filter(|&&n| laws.landmarks > n).count();
    vec![
        ("laws_still_climbing", laws.stall.is_none()),
        ("keeping_helps", laws.landmarks > plain),
        ("choice_matters", beaten >= exceed),
    ]
}

/// The lower median by landmarks, then by position.
fn median(landmarks: &[usize]) -> usize {
    let mut order: Vec<_> = (0..landmarks.len()).collect();
    order.sort_by_key(|&i| (landmarks[i], i));
    order[(order.len() - 1) / 2]
}

/// Every arm, the follow-ups and the decision. Prints no outcome.
fn experiment(s: &Settings, out: &Path) -> Result<Vec<(&'static str, bool)>> {
    fs::create_dir(out)?;
    fs::write(out.join("config.txt"), format!("{s:#?}\n"))?;
    let (known, base) = plain(s, Some(out))?;
    let base = base.ok_or("missing plain search")?;
    let single = [
        ("laws", Rule::Laws),
        ("variety", Rule::Variety),
        ("usage", Rule::Usage),
        ("cheapest", Rule::Cheapest),
        ("hand", Rule::Hand(HAND)),
    ];
    let mut all = vec![base];
    let mut cost = String::from("arm\tproof_expansions\n");
    for (name, rule) in &single {
        let c = climb(rule, &known, s)?;
        let o = report(name, &c, s, out)?;
        follow_up(&c, &o, &known, s, out)?;
        writeln!(cost, "{name}\t{}", c.expansions)?;
        all.push(o);
        println!("{name} done");
    }
    let seeds: Vec<_> = (0..s.random_arms as u64)
        .map(|i| s.random_seed + i)
        .collect();
    let mut random = Vec::new();
    for seed in &seeds {
        let c = climb(&Rule::Random(*seed), &known, s)?;
        random.push(report(&format!("random-{seed}"), &c, s, out)?);
    }
    let landmarks: Vec<_> = random.iter().map(|o| o.landmarks).collect();
    let middle = median(&landmarks);
    let c = climb(&Rule::Random(seeds[middle]), &known, s)?;
    follow_up(&c, &random[middle], &known, s, out)?;
    println!("random arms done");
    let answers = decide(&all[1], all[0].landmarks, &landmarks, s.exceed);
    all.extend(random);
    let mut text = String::from("arm\tlandmarks\tbasic\tstall_round\n");
    for o in &all {
        let stall = match o.stall {
            Some(n) => n.to_string(),
            None if o.name == "no-keeping" => "-".into(),
            None => "none".into(),
        };
        writeln!(text, "{}\t{}\t{}\t{stall}", o.name, o.landmarks, o.basic)?;
    }
    fs::write(out.join("summary.tsv"), text)?;
    fs::write(out.join("accounting.tsv"), cost)?;
    let mut text = String::from("question\tanswer\n");
    for (question, answer) in &answers {
        writeln!(text, "{question}\t{answer}")?;
    }
    fs::write(out.join("decision.tsv"), text)?;
    fs::write(out.join("COMPLETE"), "")?;
    Ok(answers)
}

/// The hand-picked arm and two random arms whose seeds are not used again.
fn calibrate(s: &Settings, out: &Path) -> Result<()> {
    if s.frozen {
        return Err("calibration ends when the settings are frozen".into());
    }
    fs::create_dir(out)?;
    fs::write(out.join("config.txt"), format!("{s:#?}\n"))?;
    let (known, _) = plain(s, None)?;
    let arms = [
        ("hand", Rule::Hand(HAND)),
        ("random-9000", Rule::Random(9000)),
        ("random-9001", Rule::Random(9001)),
    ];
    for (name, rule) in arms {
        println!("{:?}", report(name, &climb(&rule, &known, s)?, s, out)?);
    }
    fs::write(out.join("COMPLETE"), "")?;
    Ok(())
}

/// Check every saved proof again from its text.
fn replay(out: &Path) -> Result<usize> {
    if !out.join("COMPLETE").exists() {
        return Err("run is not complete".into());
    }
    let mut total = 0;
    for entry in fs::read_dir(out)? {
        let dir = entry?.path();
        if dir.join("theorems.tsv").exists() {
            let read = |name| fs::read_to_string(dir.join(name));
            total += laws::replay(
                &read("vocabulary.tsv")?,
                &read("theorems.tsv")?,
                &read("certificates.txt")?,
            )?;
        }
    }
    Ok(total)
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["calibrate", out, changes @ ..] => {
            calibrate(&Settings::parse(PLAN, changes)?, Path::new(out))
        }
        ["run", out] => {
            let s = Settings::parse(PLAN, &[])?;
            if !s.frozen {
                return Err("settings are not frozen, so the experiment may not run".into());
            }
            experiment(&s, Path::new(out)).map(|_| ())
        }
        ["replay", out] => {
            println!("replayed {} theorems", replay(Path::new(out))?);
            Ok(())
        }
        _ => Err("usage: experiment07 calibrate OUT [key=value ...] | run OUT | replay OUT".into()),
    }
}
