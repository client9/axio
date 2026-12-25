//! The loop: search, keep two functions, repeat with those cheap.
use crate::landmarks::{Group, Reference, PANEL};
use crate::observer::{possible, Hit, Observer, CHECKS, FRESH, FUEL};
use crate::old::{copy, uses_all_inputs};
use crate::search::{parallel, Fail, Limits, Mode, Outputs, Search, Tally, Tests};
use crate::values::{tuples, SplitMix};
use axio::{Arena, Definition, FuncId};
use std::collections::{HashMap, HashSet};

pub struct Settings {
    pub rounds: usize,
    /// Effort in each round.
    pub effort: usize,
    pub keep: usize,
    pub candidates: usize,
    pub tests: Tests,
}

pub enum Rule {
    Random(u64),
    /// Reference functions in order of preference. A ceiling, not a discovery.
    Hand(&'static [&'static str]),
}

type Key = (usize, u128);

struct Known {
    id: FuncId,
    cost: usize,
    work: u64,
    order: usize,
    outputs: Outputs,
}

pub struct Kept {
    pub round: usize,
    pub cost: usize,
    pub id: FuncId,
    pub note: &'static str,
    /// Copies merged into it that were rechecked, that differ, and that ran
    /// out of fuel before they could be settled.
    pub recheck: [usize; 3],
}

pub struct Climb {
    pub store: Arena,
    pub kept: Vec<Kept>,
    pub tallies: Vec<Tally>,
    /// First round and match, for the reference list and then the fresh list.
    pub hits: Vec<Option<(usize, Hit)>>,
}

const RECHECK_TO: u64 = 20;
const RECHECK_COPIES: usize = 20;

/// Compare a function with copies merged into it, beyond the merging grid.
fn recheck(a: &mut Arena, f: FuncId, copies: &[Definition], fuel: u64) -> Result<[usize; 3], Fail> {
    let ids: Result<Vec<_>, _> = copies
        .iter()
        .take(RECHECK_COPIES)
        .map(|&d| a.define(d))
        .collect();
    let (ids, a) = (ids?, &*a);
    let inputs = tuples(a.definition(f).arity(), RECHECK_TO);
    let mine: Vec<_> = inputs.iter().map(|p| a.eval(f, p, fuel).ok()).collect();
    let all = parallel(ids.len(), |i| {
        let theirs = inputs.iter().map(|p| a.eval(ids[i], p, fuel).ok());
        let mut result = (false, false);
        for (x, y) in mine.iter().zip(theirs) {
            match (x, y) {
                (Some(x), Some(y)) => result.0 |= *x != y,
                _ => result.1 = true,
            }
        }
        result
    });
    let wrong = all.iter().filter(|r| r.0).count();
    Ok([all.len(), wrong, all.iter().filter(|r| !r.0 && r.1).count()])
}

pub fn climb(rule: &Rule, s: &Settings) -> Result<Climb, Fail> {
    let mut store = Arena::new(1_000_000_000);
    let mut known: HashMap<Key, Known> = HashMap::new();
    let mut kept: Vec<Kept> = vec![];
    let mut used: HashSet<Key> = HashSet::new();
    let mut names: HashMap<Key, Vec<&'static str>> = HashMap::new();
    let mut random = SplitMix(match rule {
        Rule::Random(seed) => *seed,
        Rule::Hand(_) => 0,
    });
    let mut tallies = vec![];
    let mut hits: Vec<Option<(usize, Hit)>> =
        (0..PANEL.len() + FRESH.len()).map(|_| None).collect();
    for round in 1..=s.rounds {
        let ids: Vec<_> = kept.iter().map(|k| k.id).collect();
        let limits = Limits {
            effort: s.effort,
            cost: usize::MAX,
        };
        let tests = Tests {
            remember: true,
            ..s.tests.clone()
        };
        let mut seen = Observer::new(s.tests.wide);
        let mut found = Search::run(Mode::Full, limits, tests, (&store, &ids), &mut seen)?;
        for (slot, h) in hits.iter_mut().zip(seen.hits) {
            if slot.is_none() {
                *slot = h.map(|h| (round, h));
            }
        }
        tallies.push(found.tally);
        for (key, outputs) in std::mem::take(&mut found.remembered) {
            if !uses_all_inputs(&small(&outputs, key.0, &s.tests), key.0, s.tests.grid) {
                continue;
            }
            let e = &found.found[&key];
            let order = known.len();
            if let Some(old) = known.get_mut(&key) {
                // A cheaper route may have opened. Prefer the faster version.
                old.cost = old.cost.min(e.cost);
                if e.work < old.work && !used.contains(&key) {
                    old.id = copy(&found.arena, &mut store, e.id)?;
                    old.work = e.work;
                }
            } else {
                let id = copy(&found.arena, &mut store, e.id)?;
                known.insert(
                    key,
                    Known {
                        id,
                        cost: e.cost,
                        work: e.work,
                        order,
                        outputs,
                    },
                );
            }
        }
        if round == s.rounds {
            break;
        }
        let mut list: Vec<_> = known.iter().filter(|(k, _)| !used.contains(*k)).collect();
        list.sort_unstable_by_key(|(_, k)| (k.cost, k.order));
        list.truncate(s.candidates);
        let mut picks: Vec<(usize, &'static str)> = vec![];
        match rule {
            Rule::Random(_) => {
                let mut left: Vec<_> = (0..list.len()).collect();
                while picks.len() < s.keep && !left.is_empty() {
                    picks.push((left.remove(random.below(left.len() as u64) as usize), ""));
                }
            }
            Rule::Hand(wishes) => {
                for (key, x) in &list {
                    names.entry(**key).or_insert_with(|| {
                        let fit = |p: &&Reference| {
                            p.arity == key.0
                                && possible(p, &x.outputs, s.tests.wide)
                                && p.confirms(&store, x.id, p.check_max(CHECKS), FUEL)
                        };
                        PANEL.iter().filter(fit).map(|p| p.name).collect()
                    });
                }
                let have: HashSet<_> = kept.iter().map(|k| k.note).collect();
                for name in wishes.iter().filter(|n| !have.contains(*n)) {
                    let hit = list.iter().position(|(key, _)| names[*key].contains(name));
                    if let Some(i) = hit.filter(|i| picks.iter().all(|p| p.0 != *i)) {
                        picks.push((i, name));
                    }
                    if picks.len() == s.keep {
                        break;
                    }
                }
            }
        }
        let chosen: Vec<_> = picks
            .iter()
            .map(|&(i, note)| (*list[i].0, list[i].1.id, list[i].1.cost, note))
            .collect();
        for (key, id, cost, note) in chosen {
            used.insert(key);
            // Copies seen this round, when this round found the function.
            let copies = found.copies.get(&key).cloned().unwrap_or_default();
            let recheck = match found.found.get(&key).map(|e| e.id) {
                Some(f) => recheck(&mut found.arena, f, &copies, s.tests.fuel)?,
                None => [0; 3],
            };
            kept.push(Kept {
                round,
                cost,
                id,
                note,
                recheck,
            });
        }
    }
    Ok(Climb {
        store,
        kept,
        tallies,
        hits,
    })
}

/// The part of a wide grid through the small one.
fn small(outputs: &Outputs, arity: usize, t: &Tests) -> Outputs {
    let inputs = tuples(arity, t.wide);
    let inside = |p: &Vec<u64>| p.iter().all(|&x| x <= t.grid);
    inputs
        .iter()
        .zip(outputs)
        .filter(|(p, _)| inside(p))
        .map(|x| *x.1)
        .collect()
}

impl Climb {
    pub fn count(&self, group: impl Fn(&Reference) -> bool) -> usize {
        self.hits
            .iter()
            .zip(PANEL)
            .filter(|(h, p)| h.is_some() && group(p))
            .count()
    }
    pub fn landmarks(&self) -> usize {
        self.count(Reference::is_landmark)
    }
    pub fn basics(&self) -> usize {
        self.count(|p| p.group == Group::Basic)
    }
    pub fn fresh(&self) -> usize {
        self.hits[PANEL.len()..]
            .iter()
            .filter(|h| h.is_some())
            .count()
    }
    /// The first of two rounds in a row, after round 1, that reach no function
    /// of the reference list for the first time. Fresh functions do not count.
    pub fn stall(&self) -> Option<usize> {
        let listed = self
            .hits
            .iter()
            .zip(PANEL)
            .filter(|(_, p)| p.group != Group::Helper);
        let reached: HashSet<_> = listed
            .filter_map(|(h, _)| h.as_ref().map(|h| h.0))
            .collect();
        (2..self.tallies.len()).find(|n| !reached.contains(n) && !reached.contains(&(n + 1)))
    }
}
