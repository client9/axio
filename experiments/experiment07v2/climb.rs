//! The loop with trials. Every arm picks from the same kind of candidate list.
use crate::landmarks::{Reference, PANEL};
use crate::search::{self, Fail, Found};
use crate::settings::Settings;
use axio::{Arena, FuncId};
use std::collections::{HashMap, HashSet};

/// Outputs on the grid. Unary and binary vectors differ in length.
pub type Behavior = Vec<u64>;

pub enum Rule {
    /// Most targets reached in a short search.
    Shortening,
    /// Most behaviors reached that the arm has not seen.
    NewReach,
    Random(u64),
    /// Human choices, most wanted first.
    Hand(&'static [&'static str]),
}

#[derive(Clone)]
struct Known {
    id: FuncId,
    cost: usize,
    order: usize,
}

pub struct Candidate {
    pub outputs: Behavior,
    pub cost: usize,
    /// Its number in the store.
    pub id: FuncId,
}

pub struct Kept {
    pub round: usize,
    pub cost: usize,
    pub outputs: Behavior,
    pub id: FuncId,
    pub note: &'static str,
    pub score: Option<usize>,
}

pub struct Round {
    pub found: Found,
    pub outputs: Vec<Option<Behavior>>,
    /// Behaviors that depend on all inputs and are new to the arm.
    pub fresh: usize,
    pub candidates: usize,
    pub targets: Vec<Behavior>,
    pub trial: usize,
}

pub struct Climb {
    pub rounds: Vec<Round>,
    pub kept: Vec<Kept>,
    /// First definition of every behavior seen, with everything it calls.
    pub store: Arena,
    /// Round, pick, candidate position and score of every trial.
    pub trials: Vec<[usize; 4]>,
    /// Definitions generated in trials.
    pub effort: usize,
}

pub struct SplitMix(pub u64);
impl SplitMix {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: u64) -> u64 {
        loop {
            let x = self.next();
            if x < u64::MAX - u64::MAX % n {
                return x % n;
            }
        }
    }
}

/// The same function with its inputs exchanged.
pub fn swapped(outputs: &[u64], grid: u64) -> Behavior {
    let side = grid as usize + 1;
    if outputs.len() == side {
        return outputs.to_vec();
    }
    (0..side * side)
        .map(|i| outputs[i % side * side + i / side])
        .collect()
}

/// Positions of the highest scores. Ties go to the earlier position.
pub fn ranked(scores: &[usize]) -> Vec<usize> {
    let mut order: Vec<_> = (0..scores.len()).collect();
    order.sort_by_key(|&i| (std::cmp::Reverse(scores[i]), i));
    order
}

/// What a trial counts.
pub enum Count<'a> {
    Targets(&'a HashSet<&'a Behavior>),
    Unseen(&'a HashSet<&'a Behavior>),
}

/// Search with one more cheap function and count what it reaches. The function
/// itself and its swapped form never count.
pub fn trial(
    store: &Arena,
    kept: &[FuncId],
    c: &Candidate,
    size: usize,
    count: &Count,
    s: &Settings,
) -> Result<usize, Fail> {
    let mut with = kept.to_vec();
    with.push(c.id);
    let found = search::search(store, &with, size)?;
    let other = swapped(&c.outputs, s.grid);
    let mut reached = HashSet::new();
    for &(f, _) in &found.emitted {
        let Some(out) = search::outputs(&found.arena, f, s.grid, s.fuel) else {
            continue;
        };
        let counts = match count {
            Count::Targets(set) => set.contains(&out),
            Count::Unseen(seen) => {
                let arity = found.arena.definition(f).arity();
                !seen.contains(&out) && search::uses_all_inputs(&out, arity, s.grid)
            }
        };
        if counts && out != c.outputs && out != other {
            reached.insert(out);
        }
    }
    Ok(reached.len())
}

/// Try candidates side by side. Results keep the order of the list.
fn trials(
    store: &Arena,
    kept: &[FuncId],
    list: &[&Candidate],
    size: usize,
    count: &Count,
    s: &Settings,
) -> Result<Vec<usize>, Fail> {
    let one = |i: usize| trial(store, kept, list[i], size, count, s).map_err(|e| e.to_string());
    let all: Result<Vec<_>, String> = search::parallel(list.len(), one).into_iter().collect();
    Ok(all?)
}

/// The first definition that matches a reference on the larger grid.
pub fn reference(
    p: &Reference,
    found: &Found,
    outputs: &[Option<Behavior>],
    s: &Settings,
) -> Result<Option<String>, Fail> {
    let a = &found.arena;
    let hit = found.emitted.iter().zip(outputs).find(|((f, _), out)| {
        let arity = a.definition(*f).arity();
        out.as_ref().is_some_and(|o| p.fits(o, arity, s.grid))
            && p.confirms(a, *f, p.check_max(s.checks), s.landmark_fuel)
    });
    hit.map(|((f, _), _)| search::standalone(a, *f)).transpose()
}

/// Run one arm.
pub fn climb(rule: &Rule, s: &Settings) -> Result<Climb, Fail> {
    let mut c = Climb {
        rounds: vec![],
        kept: vec![],
        store: search::arena(),
        trials: vec![],
        effort: 0,
    };
    let mut ids: Vec<FuncId> = Vec::new();
    let mut known: HashMap<Behavior, Known> = HashMap::new();
    let mut random = SplitMix(if let Rule::Random(seed) = rule {
        *seed
    } else {
        0
    });
    let mut names: HashMap<Behavior, Vec<&'static str>> = HashMap::new();
    for number in 1..=s.rounds {
        let found = search::search(&c.store, &ids, s.budget)?;
        let outputs = search::observe(&found, s.grid, s.fuel);
        let mut fresh = 0;
        let mut here: HashSet<&Behavior> = HashSet::new();
        let mut targets = Vec::new();
        for (&(f, cost), out) in found.emitted.iter().zip(&outputs) {
            let Some(out) = out else { continue };
            let arity = found.arena.definition(f).arity();
            if !search::uses_all_inputs(out, arity, s.grid) || !here.insert(out) {
                continue;
            }
            if cost == found.complete {
                targets.push(out.clone());
            }
            let order = known.len();
            match known.get_mut(out) {
                None => {
                    fresh += 1;
                    let id = search::copy(&found.arena, &mut c.store, f)?;
                    known.insert(out.clone(), Known { id, cost, order });
                }
                // A cheaper route may have opened. Keep the first definition.
                Some(old) => old.cost = old.cost.min(cost),
            }
        }
        let limit = found.complete;
        let trial_size = found
            .emitted
            .iter()
            .take_while(|x| x.1 + s.gap <= limit)
            .count();
        let mut round = Round {
            found,
            outputs,
            fresh,
            candidates: 0,
            targets,
            trial: trial_size,
        };
        if number < s.rounds {
            let mut list: Vec<(&Behavior, &Known)> = known
                .iter()
                .filter(|(b, _)| !c.kept.iter().any(|x| x.outputs == **b))
                .collect();
            list.sort_unstable_by_key(|(_, k)| (k.cost, k.order));
            list.truncate(s.candidates);
            let list: Vec<Candidate> = list
                .into_iter()
                .map(|(b, k)| Candidate {
                    outputs: b.clone(),
                    cost: k.cost,
                    id: k.id,
                })
                .collect();
            round.candidates = list.len();
            let mut picks: Vec<(usize, &'static str, Option<usize>)> = Vec::new();
            match rule {
                Rule::Random(_) => {
                    let mut left: Vec<_> = (0..list.len()).collect();
                    while picks.len() < s.keep && !left.is_empty() {
                        picks.push((
                            left.remove(random.below(left.len() as u64) as usize),
                            "",
                            None,
                        ));
                    }
                }
                Rule::Hand(wishes) => {
                    for x in &list {
                        names.entry(x.outputs.clone()).or_insert_with(|| {
                            let arity = c.store.definition(x.id).arity();
                            let fit = |p: &&Reference| {
                                p.fits(&x.outputs, arity, s.grid)
                                    && p.confirms(
                                        &c.store,
                                        x.id,
                                        p.check_max(s.checks),
                                        s.landmark_fuel,
                                    )
                            };
                            PANEL.iter().filter(fit).map(|p| p.name).collect()
                        });
                    }
                    let have: HashSet<_> = c.kept.iter().map(|k| k.note).collect();
                    for name in wishes.iter().filter(|n| !have.contains(*n)) {
                        let hit = list.iter().position(|x| names[&x.outputs].contains(name));
                        if let Some(i) = hit.filter(|i| picks.iter().all(|p| p.0 != *i)) {
                            picks.push((i, name, None));
                        }
                        if picks.len() == s.keep {
                            break;
                        }
                    }
                }
                Rule::Shortening | Rule::NewReach => {
                    let targets: HashSet<_> = round.targets.iter().collect();
                    let seen: HashSet<_> = known.keys().collect();
                    let count = if matches!(rule, Rule::Shortening) {
                        Count::Targets(&targets)
                    } else {
                        Count::Unseen(&seen)
                    };
                    let mut with = ids.clone();
                    let mut order: Vec<usize> = (0..list.len()).collect();
                    for pick in 1..=s.keep.min(list.len()) {
                        let some: Vec<_> = order.iter().map(|&i| &list[i]).collect();
                        let scores = trials(&c.store, &with, &some, trial_size, &count, s)?;
                        c.effort += some.len() * trial_size;
                        c.trials.extend(
                            order
                                .iter()
                                .zip(&scores)
                                .map(|(&i, &v)| [number, pick, i, v]),
                        );
                        let rank = ranked(&scores);
                        let best = order[rank[0]];
                        picks.push((best, "", Some(scores[rank[0]])));
                        with.push(list[best].id);
                        // Retry the next best with the first pick already
                        // cheap. List order decides ties, as before.
                        order = rank[1..].iter().take(s.second).map(|&r| order[r]).collect();
                        order.sort_unstable();
                    }
                }
            }
            for (i, note, score) in picks {
                let x = &list[i];
                ids.push(x.id);
                c.kept.push(Kept {
                    round: number,
                    cost: x.cost,
                    outputs: x.outputs.clone(),
                    id: x.id,
                    note,
                    score,
                });
            }
        }
        c.rounds.push(round);
    }
    Ok(c)
}

impl Climb {
    /// First round and definition that match each reference.
    pub fn references(&self, s: &Settings) -> Result<Vec<Option<(usize, String)>>, Fail> {
        let mut all: Vec<Option<(usize, String)>> = vec![None; PANEL.len()];
        for (n, r) in self.rounds.iter().enumerate() {
            for (slot, p) in all.iter_mut().zip(PANEL).filter(|(slot, _)| slot.is_none()) {
                *slot = reference(p, &r.found, &r.outputs, s)?.map(|text| (n + 1, text));
            }
        }
        Ok(all)
    }

    /// Repeat one round's search with a larger budget and the same functions.
    pub fn again(
        &self,
        number: usize,
        s: &Settings,
    ) -> Result<(Found, Vec<Option<Behavior>>), Fail> {
        let ids: Vec<_> = self
            .kept
            .iter()
            .filter(|k| k.round < number)
            .map(|k| k.id)
            .collect();
        let found = search::search(&self.store, &ids, s.budget * s.follow_up)?;
        let outputs = search::observe(&found, s.grid, s.fuel);
        Ok((found, outputs))
    }
}

/// The first of two rounds in a row, after round 1, that reach no function of
/// the reference list for the first time. `reached` holds those first rounds.
pub fn stall(reached: &[usize], rounds: usize) -> Option<usize> {
    let quiet = |n: usize| !reached.contains(&n);
    (2..rounds).find(|&n| quiet(n) && quiet(n + 1))
}
