//! Experiment 07 v2. Try each candidate as a cheap block, and keep the ones
//! that bring costly known functions within reach.
mod climb;
#[path = "../experiment07/landmarks.rs"]
mod landmarks;
#[allow(dead_code)]
#[path = "../experiment07/search.rs"]
mod search;
mod settings;
#[cfg(test)]
mod tests;

use climb::{climb, Climb, Rule};
use landmarks::{Group, PANEL};
use search::Fail;
use settings::Settings;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

type Result<T> = std::result::Result<T, Fail>;
/// First round and standalone definition for each reference.
type Hits = Vec<Option<(usize, String)>>;

const PLAN: &str = include_str!("plan.tsv");

/// The version 1 list, most wanted first.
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

fn list(values: &[u64]) -> String {
    values
        .iter()
        .map(u64::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

/// Write one arm. The hand arm and random arms have no trials.
fn report(name: &str, c: &Climb, s: &Settings, out: &Path) -> Result<Outcome> {
    let dir = out.join(name);
    fs::create_dir(&dir)?;
    let hits = c.references(s)?;
    let mut rounds = String::from(
        "round\tdefinitions\tcomplete_cost\tfailed\tnew_behaviors\tcandidates\ttargets\ttrial_definitions\tnew_named\n",
    );
    let mut targets = String::from("round\toutputs\n");
    for (i, r) in c.rounds.iter().enumerate() {
        let named = PANEL
            .iter()
            .zip(&hits)
            .filter(|(p, h)| p.group != Group::Helper && h.as_ref().is_some_and(|h| h.0 == i + 1));
        writeln!(
            rounds,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            i + 1,
            r.found.emitted.len(),
            r.found.complete,
            r.outputs.iter().filter(|o| o.is_none()).count(),
            r.fresh,
            r.candidates,
            r.targets.len(),
            r.trial,
            named.count()
        )?;
        for t in &r.targets {
            writeln!(targets, "{}\t{}", i + 1, list(t))?;
        }
    }
    fs::write(dir.join("rounds.tsv"), rounds)?;
    let mut kept = String::from("after_round\tcost\tname\tscore\tdefinition\toutputs\n");
    for k in &c.kept {
        let score = k.score.map_or("-".into(), |x| x.to_string());
        let text = search::standalone(&c.store, k.id)?;
        writeln!(
            kept,
            "{}\t{}\t{}\t{score}\t{text}\t{}",
            k.round,
            k.cost,
            k.note,
            list(&k.outputs)
        )?;
    }
    fs::write(dir.join("kept.tsv"), kept)?;
    fs::write(dir.join("references.tsv"), table(&hits))?;
    if !c.trials.is_empty() {
        let mut text = String::from("round\tpick\tcandidate\tscore\n");
        for [round, pick, candidate, score] in &c.trials {
            writeln!(text, "{round}\t{pick}\t{candidate}\t{score}")?;
        }
        fs::write(dir.join("trials.tsv"), text)?;
        fs::write(dir.join("targets.tsv"), targets)?;
    }
    Ok(outcome(name, &hits, s.rounds))
}

/// One plain search of a given size. Outputs are compared and dropped, so
/// memory holds only the definitions.
fn plain(size: usize, s: &Settings) -> Result<Hits> {
    const BLOCK: usize = 1024;
    let found = search::search(&search::arena(), &[], size)?;
    let blocks: Vec<_> = found.emitted.chunks(BLOCK).collect();
    let scan = |b: usize| -> Vec<(usize, usize)> {
        let mut hits = Vec::new();
        for (i, &(f, _)) in blocks[b].iter().enumerate() {
            let Some(o) = search::outputs(&found.arena, f, s.grid, s.fuel) else {
                continue;
            };
            let arity = found.arena.definition(f).arity();
            let fits = PANEL
                .iter()
                .enumerate()
                .filter(|(_, p)| p.fits(&o, arity, s.grid));
            hits.extend(fits.map(|(n, _)| (n, b * BLOCK + i)));
        }
        hits
    };
    let mut hits: Hits = vec![None; PANEL.len()];
    for (n, i) in search::parallel(blocks.len(), scan).into_iter().flatten() {
        let (p, f) = (&PANEL[n], found.emitted[i].0);
        if hits[n].is_none() && p.confirms(&found.arena, f, p.check_max(s.checks), s.landmark_fuel)
        {
            hits[n] = Some((1, search::standalone(&found.arena, f)?));
        }
    }
    Ok(hits)
}

/// Repeat a stalled round with more budget. Lists named functions that the
/// arm had not reached before that round.
fn follow_up(c: &Climb, o: &Outcome, s: &Settings, out: &Path) -> Result<()> {
    let Some(n) = o.stall else { return Ok(()) };
    let before = c.references(s)?;
    let (found, outputs) = c.again(n, s)?;
    let mut hits: Hits = Vec::new();
    for (p, old) in PANEL.iter().zip(&before) {
        let new = p.group != Group::Helper && old.as_ref().is_none_or(|h| h.0 >= n);
        let hit = if new {
            climb::reference(p, &found, &outputs, s)?
        } else {
            None
        };
        hits.push(hit.map(|text| (n, text)));
    }
    fs::write(out.join(&o.name).join("follow-up.tsv"), table(&hits))?;
    Ok(())
}

/// The three conditions. Shortening works when all of them hold.
fn decide(main: usize, plain: usize, random: &[usize], s: &Settings) -> Vec<(&'static str, bool)> {
    let beaten = random.iter().filter(|&&n| main > n).count();
    let all = vec![
        ("enough_landmarks", main >= s.needed),
        ("exceeds_random", beaten >= s.exceed),
        ("exceeds_equal_effort", main > plain),
    ];
    let works = all.iter().all(|x| x.1);
    all.into_iter()
        .chain([("shortening_works", works)])
        .collect()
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
    let mut all = Vec::new();
    let mut cost = String::from("arm\ttrial_definitions\n");
    let mut effort = 0;
    let single = [
        ("shortening", Rule::Shortening),
        ("new-reach", Rule::NewReach),
        ("hand", Rule::Hand(HAND)),
    ];
    for (name, rule) in &single {
        let c = climb(rule, s)?;
        let o = report(name, &c, s, out)?;
        follow_up(&c, &o, s, out)?;
        writeln!(cost, "{name}\t{}", c.effort)?;
        if matches!(rule, Rule::Shortening) {
            effort = c.effort;
        }
        all.push(o);
        println!("{name} done");
    }
    let mut random = Vec::new();
    for i in 0..s.random_arms as u64 {
        let seed = s.random_seed + i;
        let c = climb(&Rule::Random(seed), s)?;
        random.push(report(&format!("random-{seed}"), &c, s, out)?);
    }
    let landmarks: Vec<_> = random.iter().map(|o| o.landmarks).collect();
    let middle = median(&landmarks);
    let c = climb(&Rule::Random(s.random_seed + middle as u64), s)?;
    follow_up(&c, &random[middle], s, out)?;
    drop(c);
    println!("random arms done");
    let size = effort + s.budget * s.rounds;
    let hits = plain(size, s)?;
    writeln!(cost, "no-keeping\t{size}")?;
    fs::create_dir(out.join("no-keeping"))?;
    fs::write(out.join("no-keeping/references.tsv"), table(&hits))?;
    let base = outcome("no-keeping", &hits, 1);
    println!("no-keeping done");
    let answers = decide(all[0].landmarks, base.landmarks, &landmarks, s);
    all.push(base);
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
    let mut text = String::from("condition\tresult\n");
    for (name, value) in &answers {
        writeln!(text, "{name}\t{value}")?;
    }
    fs::write(out.join("decision.tsv"), text)?;
    fs::write(out.join("COMPLETE"), "")?;
    Ok(answers)
}

/// The hand-picked arm and two spare random arms.
fn calibrate(s: &Settings, out: &Path) -> Result<()> {
    fs::create_dir(out)?;
    fs::write(out.join("config.txt"), format!("{s:#?}\n"))?;
    let arms = [
        ("hand", Rule::Hand(HAND)),
        ("random-9000", Rule::Random(9000)),
        ("random-9001", Rule::Random(9001)),
    ];
    for (name, rule) in arms {
        println!("{:?}", report(name, &climb(&rule, s)?, s, out)?);
    }
    fs::write(out.join("COMPLETE"), "")?;
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let open = |changes: &[&str]| -> Result<Settings> {
        let s = Settings::parse(PLAN, changes)?;
        if s.frozen {
            return Err("calibration ends when the settings are frozen".into());
        }
        Ok(s)
    };
    match args.as_slice() {
        ["calibrate", out, changes @ ..] => calibrate(&open(changes)?, Path::new(out)),
        // The main rule's total trial cost. Nothing about its choices.
        ["cost", changes @ ..] => {
            let s = open(changes)?;
            println!("trial definitions {}", climb(&Rule::Shortening, &s)?.effort);
            Ok(())
        }
        // Whether a plain search of this size fits. Nothing about its hits.
        ["fit", size] => {
            plain(size.parse()?, &open(&[])?)?;
            println!("plain search of {size} definitions fits");
            Ok(())
        }
        ["run", out] => {
            let s = Settings::parse(PLAN, &[])?;
            if !s.frozen {
                return Err("settings are not frozen, so the experiment may not run".into());
            }
            experiment(&s, Path::new(out)).map(|_| ())
        }
        _ => Err("usage: experiment07v2 calibrate OUT [key=value ...] | cost [key=value ...] | fit SIZE | run OUT".into()),
    }
}
