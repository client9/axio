//! Experiment 09. The Experiment 07 loop on a search without repeats.
mod climb;
#[path = "../experiment07/landmarks.rs"]
mod landmarks;
mod observer;
#[allow(dead_code)]
#[path = "../experiment07/search.rs"]
mod old;
mod search;
#[cfg(test)]
mod tests;
mod values;

use climb::{climb, Rule, Settings};
use landmarks::PANEL;
use observer::Observer;
use search::{Fail, Limits, Mode, Search, Tests};
use std::fmt::Write;
use std::fs;
use std::path::Path;
use std::time::Instant;

type Result<T> = std::result::Result<T, Fail>;

fn settings() -> Tests {
    Tests {
        grid: 5,
        wide: 12,
        fuel: 100_000,
        extra: 40,
        largest: 20,
        thrifty: true,
        remember: false,
    }
}

/// Functions of `one` that `other` lacks at no higher cost.
fn missing(one: &Search, other: &Search, t: &Tests) -> (usize, Vec<(usize, String)>) {
    let mut lost: Vec<_> = one
        .found
        .iter()
        .filter(|(key, e)| other.found.get(key).is_none_or(|o| o.cost > e.cost))
        .map(|(_, e)| (e.cost, e.id))
        .collect();
    lost.sort_unstable();
    let row = |s: &Search, f| -> Vec<Option<u64>> {
        let inputs = values::tuples(s.arena.definition(f).arity(), t.wide);
        inputs
            .iter()
            .map(|p| s.arena.eval(f, p, t.fuel).ok())
            .collect()
    };
    let theirs: Vec<_> = other.found.values().map(|e| (e.cost, e.id)).collect();
    // Only functions with the same outputs through the small grid can agree.
    let small = |s: &Search, f| {
        let inputs = values::tuples(s.arena.definition(f).arity(), t.grid);
        let row: Vec<_> = inputs
            .iter()
            .map(|p| s.arena.eval(f, p, t.fuel).unwrap_or(values::FAIL))
            .collect();
        (inputs[0].len(), search::digest(&row))
    };
    let keys = search::parallel(theirs.len(), |i| small(other, theirs[i].1));
    let mut index = std::collections::HashMap::<_, Vec<usize>>::new();
    for (i, k) in keys.into_iter().enumerate() {
        index.entry(k).or_default().push(i);
    }
    let agree = |i: usize| {
        let (cost, f) = lost[i];
        let mine = row(one, f);
        index.get(&small(one, f)).is_some_and(|c| {
            c.iter().filter(|&&j| theirs[j].0 <= cost).any(|&j| {
                let other = row(other, theirs[j].1);
                mine.iter()
                    .zip(&other)
                    .all(|(x, y)| x.is_none() || y.is_none() || x == y)
            })
        })
    };
    let fuel_only = search::parallel(lost.len(), agree);
    let real = lost.iter().zip(&fuel_only).filter(|x| !x.1);
    let real: Vec<_> = real.map(|((c, f), _)| (*c, one.arena.render(*f))).collect();
    (lost.len(), real)
}

const NONE: &[axio::FuncId] = &[];

fn plain_search(mode: Mode, effort: usize, t: Tests) -> Result<(Search, Observer)> {
    let mut o = Observer::new(t.wide);
    let empty = axio::Arena::new(1);
    let limits = Limits {
        effort,
        cost: usize::MAX,
    };
    let s = Search::run(mode, limits, t, (&empty, NONE), &mut o)?;
    Ok((s, o))
}

/// Part 1. Reports basic functions only.
fn safety(effort: usize, thrifty: bool) -> Result<()> {
    let t = Tests {
        thrifty,
        ..settings()
    };
    let clock = Instant::now();
    let (fixed, seen) = plain_search(Mode::Full, effort, t.clone())?;
    println!(
        "fixed {:.1}s {:?}",
        clock.elapsed().as_secs_f32(),
        fixed.tally
    );
    for (h, p) in seen
        .hits
        .iter()
        .zip(PANEL)
        .filter(|(_, p)| p.group == landmarks::Group::Basic)
    {
        println!(
            "  {} {}",
            p.name,
            h.as_ref()
                .map_or("missing".into(), |h| format!("cost {} {}", h.cost, h.text))
        );
    }
    for mode in [Mode::Functions, Mode::Plain] {
        let (s, _) = plain_search(
            mode,
            effort,
            Tests {
                thrifty: false,
                ..t.clone()
            },
        )?;
        let (differ, real) = missing(&s, &fixed, &t);
        let all = s.found.len();
        println!(
            "{mode:?}: of {all}, differ {differ}, lost {} ({:.3}%)",
            real.len(),
            100.0 * real.len() as f64 / all as f64
        );
        for (cost, text) in real.iter().take(8) {
            println!("    cost {cost} {text}");
        }
    }
    Ok(())
}

/// The Experiment 07 list, in the same order.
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

fn plan(effort: usize) -> Settings {
    Settings {
        rounds: 6,
        effort,
        keep: 2,
        candidates: 2_000,
        tests: settings(),
    }
}

/// Before the freeze: hand-picked, two spare seeds, and no keeping.
fn calibrate(effort: usize) -> Result<()> {
    let s = plan(effort);
    for (name, rule) in [
        ("hand", Rule::Hand(HAND)),
        ("random-9000", Rule::Random(9000)),
        ("random-9001", Rule::Random(9001)),
    ] {
        let clock = Instant::now();
        let c = climb(&rule, &s)?;
        println!(
            "{name} {:.1}s landmarks {} basic {} fresh {} stall {:?}",
            clock.elapsed().as_secs_f32(),
            c.landmarks(),
            c.basics(),
            c.fresh(),
            c.stall()
        );
        let rounds: Vec<_> = c
            .tallies
            .iter()
            .map(|t| format!("{}/{}/{}", t.complete, t.distinct, t.failed))
            .collect();
        println!("  cost/distinct/failed by round: {}", rounds.join(" "));
        for n in 1..=s.rounds {
            let hits = c.hits.iter().zip(observer::everything());
            let new: Vec<_> = hits
                .filter(|(h, p)| {
                    p.group != landmarks::Group::Basic && h.as_ref().is_some_and(|h| h.0 == n)
                })
                .map(|(_, p)| p.name)
                .collect();
            let kept: Vec<_> = c
                .kept
                .iter()
                .filter(|k| k.round == n)
                .map(|k| {
                    format!(
                        "{} at {} recheck {:?}",
                        if k.note.is_empty() {
                            c.store.render(k.id)
                        } else {
                            k.note.into()
                        },
                        k.cost,
                        k.recheck
                    )
                })
                .collect();
            println!("  round {n}: reached {new:?}; kept {}", kept.join(" | "));
        }
    }
    let clock = Instant::now();
    let (none, seen) = plain_search(Mode::Full, s.effort * s.rounds, settings())?;
    let hits: Vec<_> = seen
        .hits
        .iter()
        .zip(observer::everything())
        .filter(|(h, p)| h.is_some() && p.group != landmarks::Group::Basic)
        .map(|(_, p)| p.name)
        .collect();
    println!(
        "no keeping {:.1}s complete {} {hits:?}",
        clock.elapsed().as_secs_f32(),
        none.tally.complete
    );
    Ok(())
}

/// Set when the protocol, code and settings are committed.
const FROZEN: bool = true;
const EFFORT: usize = 200_000;
const SEEDS: std::ops::Range<u64> = 9100..9120;
const KEEPING_WINS: usize = 15;
const CHOOSING_WINS: usize = 19;

/// Random arms that beat no keeping, random arms that hand-picked beats, and
/// the two answers. Ties count against both.
fn decide(random: &[usize], hand: usize, none: usize) -> (usize, usize, bool, bool) {
    let helped = random.iter().filter(|&&r| r > none).count();
    let beaten = random.iter().filter(|&&r| hand > r).count();
    (
        helped,
        beaten,
        helped >= KEEPING_WINS,
        beaten >= CHOOSING_WINS,
    )
}

/// First match of every listed and fresh function. `-` when never reached.
fn references<'a>(
    hits: impl Iterator<Item = Option<(usize, &'a observer::Hit)>>,
) -> Result<String> {
    let mut table = String::from("function\tgroup\tround\tcost\tdefinition\n");
    for (i, (h, p)) in hits.zip(observer::everything()).enumerate() {
        if p.group == landmarks::Group::Helper {
            continue;
        }
        let group = if i < PANEL.len() {
            format!("{:?}", p.group)
        } else {
            "Fresh".into()
        };
        match h {
            Some((round, h)) => writeln!(
                table,
                "{}\t{group}\t{round}\t{}\t{}",
                p.name, h.cost, h.text
            )?,
            None => writeln!(table, "{}\t{group}\t-\t-\t-", p.name)?,
        }
    }
    Ok(table)
}

fn run(out: &Path) -> Result<()> {
    if !FROZEN {
        return Err("not frozen".into());
    }
    fs::create_dir(out)?;
    let s = plan(EFFORT);
    fs::write(out.join("config.txt"), format!("rounds {}\neffort {}\nkeep {}\ncandidates {}\n{:?}\nseeds {SEEDS:?}\nchecks {:?}\nlandmark fuel {}\nkeeping wins {KEEPING_WINS}\nchoosing wins {CHOOSING_WINS}\nhand {HAND:?}\n", s.rounds, s.effort, s.keep, s.candidates, s.tests, observer::CHECKS, observer::FUEL))?;
    let mut summary = String::from("arm\tlandmarks\tbasic\tfresh\tstall_round\n");
    let mut random = vec![];
    let mut hand = 0;
    let arms = std::iter::once(("hand".to_string(), Rule::Hand(HAND)))
        .chain(SEEDS.map(|n| (format!("random-{n}"), Rule::Random(n))));
    for (name, rule) in arms {
        let c = climb(&rule, &s)?;
        let dir = out.join(&name);
        fs::create_dir(&dir)?;
        fs::write(
            dir.join("references.tsv"),
            references(c.hits.iter().map(|h| h.as_ref().map(|(n, h)| (*n, h))))?,
        )?;
        let mut kept = String::from("after_round\tcost\tfunction\tcopies_rechecked\tcopies_wrong\tcopies_unsettled\tdefinition\n");
        for k in &c.kept {
            let note = if k.note.is_empty() { "-" } else { k.note };
            let [n, wrong, open] = k.recheck;
            writeln!(
                kept,
                "{}\t{}\t{note}\t{n}\t{wrong}\t{open}\t{}",
                k.round,
                k.cost,
                old::standalone(&c.store, k.id)?
            )?;
        }
        fs::write(dir.join("kept.tsv"), kept)?;
        let mut rounds =
            String::from("round\teffort\tcomplete_cost\tdistinct\tdefinitions\tfailed\treplaced\n");
        for (i, t) in c.tallies.iter().enumerate() {
            writeln!(
                rounds,
                "{}\t{}\t{}\t{}\t{}\t{}\t{}",
                i + 1,
                t.effort,
                t.complete,
                t.distinct,
                t.definitions,
                t.failed,
                t.replaced
            )?;
        }
        fs::write(dir.join("rounds.tsv"), rounds)?;
        let stall = c.stall().map_or("-".into(), |n| n.to_string());
        writeln!(
            summary,
            "{name}\t{}\t{}\t{}\t{stall}",
            c.landmarks(),
            c.basics(),
            c.fresh()
        )?;
        match rule {
            Rule::Hand(_) => hand = c.landmarks(),
            Rule::Random(_) => random.push(c.landmarks()),
        }
    }
    let (_, seen) = plain_search(Mode::Full, s.effort * s.rounds, settings())?;
    fs::create_dir(out.join("no-keeping"))?;
    fs::write(
        out.join("no-keeping/references.tsv"),
        references(seen.hits.iter().map(|h| h.as_ref().map(|h| (1, h))))?,
    )?;
    let found = || seen.hits.iter().zip(PANEL).filter(|(h, _)| h.is_some());
    let none = found().filter(|(_, p)| p.is_landmark()).count();
    let basic = found()
        .filter(|(_, p)| p.group == landmarks::Group::Basic)
        .count();
    let fresh = seen.hits[PANEL.len()..]
        .iter()
        .filter(|h| h.is_some())
        .count();
    writeln!(summary, "no-keeping\t{none}\t{basic}\t{fresh}\t-")?;
    fs::write(out.join("summary.tsv"), summary)?;
    let (helped, beaten, keeping, choosing) = decide(&random, hand, none);
    fs::write(out.join("decision.tsv"), format!("no_keeping\thand\trandom_above_no_keeping\trandom_below_hand\tkeeping_helps\tchoosing_matters\n{none}\t{hand}\t{helped}\t{beaten}\t{keeping}\t{choosing}\n"))?;
    fs::write(out.join("COMPLETE"), "")?;
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["safety", effort] => safety(effort.parse()?, true),
        ["safety", effort, "unfixed"] => safety(effort.parse()?, false),
        ["run", out] => run(Path::new(out)),
        ["calibrate", effort] => calibrate(effort.parse()?),
        _ => Err("usage: experiment09 run OUT | safety EFFORT [unfixed] | calibrate EFFORT".into()),
    }
}
