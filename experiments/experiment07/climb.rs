//! The loop: search, keep two functions, make them cheap, search again.
use crate::landmarks::PANEL;
use crate::search::{self, Fail, Found, Reach};
use axio::{Arena, FuncId};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug)]
pub struct Settings {
    pub frozen: bool,
    pub rounds: usize,
    pub budget: usize,
    pub keep: usize,
    pub shortlist: usize,
    pub grid: u64,
    pub fuel: u64,
    /// Inputs checked before a match counts: basic, unary, binary.
    pub checks: [u64; 3],
    pub landmark_fuel: u64,
}

impl Settings {
    pub fn parse(text: &str, changes: &[&str]) -> Result<Self, Fail> {
        let mut map = HashMap::new();
        for line in text.lines().skip(1) {
            let (key, value) = line.split_once('\t').ok_or("bad settings line")?;
            map.insert(key, value);
        }
        for change in changes {
            let (key, value) = change.split_once('=').ok_or("expected key=value")?;
            *map.get_mut(key).ok_or("unknown setting")? = value;
        }
        let n = |key: &str| -> Result<u64, Fail> {
            Ok(map.get(key).ok_or(format!("missing {key}"))?.parse()?)
        };
        Ok(Self {
            frozen: map.get("frozen") == Some(&"true"),
            rounds: n("rounds")? as usize,
            budget: n("definitions_per_round")? as usize,
            keep: n("kept_per_round")? as usize,
            shortlist: n("shortlist")? as usize,
            grid: n("grid_max")?,
            fuel: n("fuel")?,
            checks: [
                n("basic_check_max")?,
                n("unary_landmark_check_max")?,
                n("binary_landmark_check_max")?,
            ],
            landmark_fuel: n("landmark_fuel")?,
        })
    }
}

/// Outputs on the grid. Unary and binary vectors differ in length.
pub type Behavior = Vec<u64>;

pub enum Rule {
    /// Random picks from the shortlist.
    Random(u64),
    /// Human choices, in order of preference, from anything generated so far.
    Hand(&'static [&'static str]),
}

pub struct Kept {
    pub round: usize,
    pub cost: usize,
    pub definition: String,
    pub outputs: Behavior,
    pub note: &'static str,
}

pub struct Round {
    pub found: Found,
    pub outputs: Vec<Option<Behavior>>,
    /// Positions of the first definition of each new, full-input behavior.
    pub fresh: Vec<usize>,
    pub ground: usize,
    pub on_latest: usize,
}

pub struct Climb {
    pub rounds: Vec<Round>,
    pub kept: Vec<Kept>,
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

/// Behaviors of a finished search that depend on all their inputs.
pub fn behaviors(found: &Found, s: &Settings) -> HashSet<Behavior> {
    let all = search::observe(found, s.grid, s.fuel);
    let used = found.emitted.iter().zip(all).filter_map(|(&(f, _), out)| {
        out.filter(|o| search::uses_all_inputs(o, found.arena.definition(f).arity(), s.grid))
    });
    used.collect()
}

fn round(
    library: &Arena,
    kept: &[FuncId],
    latest: usize,
    seen: &HashSet<Behavior>,
    plain: &HashSet<Behavior>,
    budget: usize,
    s: &Settings,
) -> Result<Round, Fail> {
    let found = search::search(library, kept, budget)?;
    let outputs = search::observe(&found, s.grid, s.fuel);
    let mut here = HashSet::new();
    let mut fresh = Vec::new();
    for (i, out) in outputs.iter().enumerate() {
        let Some(out) = out else { continue };
        let arity = found.arena.definition(found.emitted[i].0).arity();
        if !seen.contains(out)
            && search::uses_all_inputs(out, arity, s.grid)
            && here.insert(out.clone())
        {
            fresh.push(i);
        }
    }
    let targets = found.kept[found.kept.len() - latest..].to_vec();
    let mut reach = Reach::new(&found.arena, &targets);
    let (mut ground, mut on_latest) = (0, 0);
    for &i in &fresh {
        if !plain.contains(outputs[i].as_ref().unwrap()) {
            ground += 1;
            on_latest += usize::from(reach.calls(found.emitted[i].0));
        }
    }
    Ok(Round {
        found,
        outputs,
        fresh,
        ground,
        on_latest,
    })
}

/// Run one arm. `plain` holds every behavior of the search without keeping.
pub fn climb(rule: &Rule, plain: &HashSet<Behavior>, s: &Settings) -> Result<Climb, Fail> {
    let mut library = search::arena();
    let mut ids: Vec<FuncId> = Vec::new();
    let mut latest = 0;
    let mut seen: HashSet<Behavior> = HashSet::new();
    let mut result = Climb {
        rounds: vec![],
        kept: vec![],
    };
    let mut random = SplitMix(if let Rule::Random(seed) = rule {
        *seed
    } else {
        0
    });
    // Human references generated so far, copied to the library when first met.
    let mut met: HashMap<&'static str, (FuncId, usize, Behavior)> = HashMap::new();
    for number in 1..=s.rounds {
        let r = round(&library, &ids, latest, &seen, plain, s.budget, s)?;
        if number < s.rounds {
            let mut picks: Vec<(FuncId, usize, Behavior, &'static str)> = Vec::new();
            match rule {
                Rule::Random(_) => {
                    let mut list = r.fresh.clone();
                    list.truncate(s.shortlist);
                    while picks.len() < s.keep && !list.is_empty() {
                        let i = list.remove(random.below(list.len() as u64) as usize);
                        let (f, cost) = r.found.emitted[i];
                        let id = search::copy(&r.found.arena, &mut library, f)?;
                        picks.push((id, cost, r.outputs[i].clone().unwrap(), ""));
                    }
                }
                Rule::Hand(wishes) => {
                    for &i in &r.fresh {
                        let (f, cost) = r.found.emitted[i];
                        let out = r.outputs[i].as_ref().unwrap();
                        let arity = r.found.arena.definition(f).arity();
                        for p in PANEL.iter().filter(|p| wishes.contains(&p.name)) {
                            if !met.contains_key(p.name)
                                && p.fits(out, arity, s.grid)
                                && p.confirms(
                                    &r.found.arena,
                                    f,
                                    p.check_max(s.checks),
                                    s.landmark_fuel,
                                )
                            {
                                let id = search::copy(&r.found.arena, &mut library, f)?;
                                met.insert(p.name, (id, cost, out.clone()));
                            }
                        }
                    }
                    for name in *wishes {
                        if picks.len() == s.keep {
                            break;
                        }
                        if let Some((id, cost, out)) = met.get(name) {
                            if !ids.contains(id) {
                                picks.push((*id, *cost, out.clone(), name));
                            }
                        }
                    }
                }
            }
            latest = picks.len();
            for (id, cost, outputs, note) in picks {
                ids.push(id);
                let definition = library.render(id);
                result.kept.push(Kept {
                    round: number,
                    cost,
                    definition,
                    outputs,
                    note,
                });
            }
        }
        for &i in &r.fresh {
            seen.insert(r.outputs[i].clone().unwrap());
        }
        result.rounds.push(r);
    }
    Ok(result)
}

impl Climb {
    /// First round and definition confirming each reference on the larger grid.
    pub fn references(&self, s: &Settings) -> Vec<Option<(usize, String)>> {
        let one = |p: &crate::landmarks::Reference| {
            self.rounds.iter().enumerate().find_map(|(n, r)| {
                let all = r.found.emitted.iter().zip(&r.outputs);
                let hit = all.filter(|((f, _), out)| {
                    let arity = r.found.arena.definition(*f).arity();
                    out.as_ref().is_some_and(|o| p.fits(o, arity, s.grid))
                });
                hit.map(|(&(f, _), _)| f)
                    .find(|&f| {
                        p.confirms(&r.found.arena, f, p.check_max(s.checks), s.landmark_fuel)
                    })
                    .map(|f| (n + 1, r.found.arena.render(f)))
            })
        };
        PANEL.iter().map(one).collect()
    }
}

/// The first of two rounds in a row, after round 1, that reach no function of
/// the reference list for the first time. `reached` holds those first rounds.
pub fn stall(reached: &[usize], rounds: usize) -> Option<usize> {
    let quiet = |n: usize| !reached.contains(&n);
    (2..rounds).find(|&n| quiet(n) && quiet(n + 1))
}
