//! Experiment 08. Search that builds on one version of each thing it finds.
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

use landmarks::{Group, PANEL};
use observer::Observer;
use search::{Fail, Limits, Mode, Search, Tests};
use std::fmt::Write;
use std::fs;
use std::path::Path;
use std::time::Instant;

type Result<T> = std::result::Result<T, Fail>;

fn tests(wide: u64, extra: usize, largest: u64) -> Tests {
    Tests {
        grid: 5,
        wide,
        fuel: 100_000,
        extra,
        largest,
    }
}

/// A plain function that a merged search lacks at the same lowest cost.
struct Lost {
    cost: usize,
    now: Option<usize>,
    /// The merged search has a function at no higher cost that agrees wherever
    /// both finish. Only the inputs that ran out of fuel tell them apart.
    fuel_only: bool,
    text: String,
}

/// Compare a merged search with the plain one through the same cost.
fn missing(plain: &Search, other: &Search, t: &Tests) -> Vec<Lost> {
    let rows = |s: &Search, ids: &[(axio::FuncId, usize)]| {
        search::parallel(ids.len(), |i| {
            let f = ids[i].0;
            let inputs = values::tuples(s.arena.definition(f).arity(), t.wide);
            let one = |p: &Vec<u64>| s.arena.eval(f, p, t.fuel).ok();
            inputs.iter().map(one).collect::<Vec<_>>()
        })
    };
    let mut lost: Vec<_> = plain
        .found
        .iter()
        .filter(|(key, e)| other.found.get(key).map(|o| o.cost) != Some(e.cost))
        .map(|(key, e)| (e.id, e.cost, other.found.get(key).map(|o| o.cost)))
        .collect();
    lost.sort_unstable();
    let ids: Vec<_> = lost.iter().map(|x| (x.0, x.1)).collect();
    let theirs: Vec<_> = other.found.values().map(|e| (e.id, e.cost)).collect();
    let (mine, have) = (rows(plain, &ids), rows(other, &theirs));
    let agree = |a: &[Option<u64>], b: &[Option<u64>]| {
        a.len() == b.len()
            && a.iter()
                .zip(b)
                .all(|(x, y)| x.is_none() || y.is_none() || x == y)
    };
    let all = lost
        .into_iter()
        .zip(mine)
        .map(|((id, cost, now), row)| Lost {
            cost,
            now,
            fuel_only: have
                .iter()
                .zip(&theirs)
                .any(|(r, e)| e.1 <= cost && agree(&row, r)),
            text: plain.arena.render(id),
        });
    all.collect()
}

/// Recheck the sampled merges on inputs beyond those used to merge.
fn print_merges(mut s: Search) {
    const TO: u64 = 20;
    let mut define = |m: &search::Merge| s.arena.define(m.dropped).map(|id| (id, m.kept));
    let pairs: Vec<_> = s.merges.iter().filter_map(|m| define(m).ok()).collect();
    let a = &s.arena;
    let all = search::parallel(pairs.len(), |i| {
        let (x, y) = pairs[i];
        let (mut differs, mut failed) = (false, false);
        for p in values::tuples(a.definition(x).arity(), TO) {
            match (a.eval(x, &p, 1_000_000), a.eval(y, &p, 1_000_000)) {
                (Ok(x), Ok(y)) => differs |= x != y,
                _ => failed = true,
            }
        }
        (differs, failed)
    });
    let wrong = all.iter().filter(|r| r.0).count();
    let unknown = all.iter().filter(|r| !r.0 && r.1).count();
    println!(
        "  merges sampled {}, wrong on 0-{TO} {wrong}, not settled {unknown}",
        all.len()
    );
    for (i, _) in all.iter().enumerate().filter(|(_, r)| r.0).take(3) {
        println!("    {} | {}", a.render(pairs[i].0), a.render(pairs[i].1));
    }
}

const ARMS: [(&str, Mode); 3] = [
    ("plain", Mode::Plain),
    ("functions-only", Mode::Functions),
    ("full", Mode::Full),
];
/// The last is the budget. The others are progress reports.
const EFFORTS: [usize; 4] = [20_000, 200_000, 2_000_000, 20_000_000];
const NEEDED: usize = 3;
const MARGIN: usize = 2;
/// Set when the protocol, code and settings are committed.
const FROZEN: bool = true;

fn settings() -> Tests {
    tests(12, 40, 20)
}

/// The main arm must reach enough landmarks, and enough more than plain.
fn decide(full: usize, plain: usize) -> [bool; 2] {
    [full >= NEEDED, full >= plain + MARGIN]
}

fn watched(mode: Mode, effort: usize) -> Result<(Observer, search::Tally)> {
    let t = settings();
    let mut o = Observer::new(t.wide);
    let limits = Limits {
        effort,
        cost: usize::MAX,
    };
    let s = Search::run(mode, limits, t, &mut o)?;
    Ok((o, s.tally))
}

fn run(out: &Path) -> Result<()> {
    if !FROZEN {
        return Err("not frozen".into());
    }
    fs::create_dir(out)?;
    let t = settings();
    fs::write(out.join("config.txt"), format!("{t:?}\nefforts {EFFORTS:?}\nchecks {:?}\nlandmark fuel {}\nneeded {NEEDED}\nmargin {MARGIN}\n", observer::CHECKS, observer::FUEL))?;
    let mut summary = String::from("arm\teffort\tlandmarks\tbasic\tcomplete_cost\tdistinct\texpressions\texpressions_kept\tdefinitions\tfailed\n");
    let mut last = vec![];
    for (name, mode) in ARMS {
        let mut final_run = None;
        for effort in EFFORTS {
            let (o, t) = watched(mode, effort)?;
            writeln!(
                summary,
                "{name}\t{effort}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                o.landmarks(effort),
                o.basics(effort),
                t.complete,
                t.distinct,
                t.expressions,
                t.expressions_kept,
                t.definitions,
                t.failed
            )?;
            final_run = Some(o);
        }
        let o = final_run.ok_or("no efforts")?;
        let mut table = String::from("function\tgroup\teffort\tcost\tdefinition\n");
        for (h, p) in o
            .hits
            .iter()
            .zip(PANEL)
            .filter(|(_, p)| p.group != Group::Helper)
        {
            match h {
                Some(h) => writeln!(
                    table,
                    "{}\t{:?}\t{}\t{}\t{}",
                    p.name, p.group, h.effort, h.cost, h.text
                )?,
                None => writeln!(table, "{}\t{:?}\t-\t-\t-", p.name, p.group)?,
            }
        }
        fs::create_dir(out.join(name))?;
        fs::write(out.join(name).join("references.tsv"), table)?;
        last.push(o.landmarks(usize::MAX));
    }
    fs::write(out.join("summary.tsv"), summary)?;
    let [enough, more] = decide(last[2], last[0]);
    fs::write(
        out.join("decision.tsv"),
        format!(
            "full\tplain\tenough\tmore_than_plain\tgets_further\n{}\t{}\t{enough}\t{more}\t{}\n",
            last[2],
            last[0],
            enough && more
        ),
    )?;
    fs::write(out.join("COMPLETE"), "")?;
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    if let ["run", out] = args.as_slice() {
        return run(Path::new(out));
    }
    // Times the search with the observer on. Prints no outcome.
    if let ["cost", effort] = args.as_slice() {
        for (name, mode) in ARMS {
            let clock = Instant::now();
            watched(mode, effort.parse()?)?;
            println!("{name} {:.1}s", clock.elapsed().as_secs_f32());
        }
        return Ok(());
    }
    if let ["fit", mode, effort, wide, extra, largest, merges] = args.as_slice() {
        let mode = [Mode::Plain, Mode::Functions, Mode::Full][mode.parse::<usize>()?];
        let clock = Instant::now();
        let s = Search::run(
            mode,
            Limits {
                effort: effort.parse()?,
                cost: usize::MAX,
            },
            tests(wide.parse()?, extra.parse()?, largest.parse()?),
            &mut (),
        )?;
        println!(
            "{mode:?} {:.1}s {:?}",
            clock.elapsed().as_secs_f32(),
            s.tally
        );
        if *merges == "check" {
            print_merges(s);
        }
        return Ok(());
    }
    let ["safety", cost, wide, extra, largest] = args.as_slice() else {
        return Err("usage: experiment08 run OUT | cost EFFORT | safety COST WIDE EXTRA LARGEST | fit MODE EFFORT WIDE EXTRA LARGEST none|check".into());
    };
    let limits = Limits {
        effort: usize::MAX,
        cost: cost.parse()?,
    };
    let t = tests(wide.parse()?, extra.parse()?, largest.parse()?);
    let clock = Instant::now();
    let plain = Search::run(Mode::Plain, limits.clone(), t.clone(), &mut ())?;
    println!(
        "Plain {:.1}s {:?}",
        clock.elapsed().as_secs_f32(),
        plain.tally
    );
    for mode in [Mode::Functions, Mode::Full] {
        let clock = Instant::now();
        let s = Search::run(mode, limits.clone(), t.clone(), &mut ())?;
        println!(
            "{mode:?} {:.1}s {:?}",
            clock.elapsed().as_secs_f32(),
            s.tally
        );
        let lost = missing(&plain, &s, &t);
        let real: Vec<_> = lost.iter().filter(|l| !l.fuel_only).collect();
        let (n, all) = (lost.len(), plain.found.len());
        println!(
            "  of {all}: differ {n}, by fuel only {}, lost {}",
            n - real.len(),
            real.len()
        );
        for l in real.iter().take(8) {
            println!("    cost {} now {:?} {}", l.cost, l.now, l.text);
        }
    }
    Ok(())
}
