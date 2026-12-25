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

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["safety", effort] => safety(effort.parse()?, true),
        ["safety", effort, "unfixed"] => safety(effort.parse()?, false),
        ["calibrate", effort] => calibrate(effort.parse()?),
        _ => Err("usage: experiment09 safety EFFORT [unfixed] | calibrate EFFORT".into()),
    }
}
