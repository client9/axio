//! The loop: search, keep two functions, make them cheap, search again.
use crate::landmarks::{Reference, PANEL};
use crate::laws::{self, Laws, Theorem};
use crate::search::{self, Fail, Found, Reach};
use axio::{Arena, Definition, Expr, ExprId, FuncId};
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
    pub random_arms: usize,
    pub exceed: usize,
    pub random_seed: u64,
    pub follow_up: usize,
    pub law_term_size: usize,
    pub law_grid: u64,
    pub law_fuel: u64,
    pub law_expansions: usize,
    pub law_goal_expansions: usize,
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
            random_arms: n("random_arms")? as usize,
            exceed: n("random_arms_to_exceed")? as usize,
            random_seed: n("random_seed_first")?,
            follow_up: n("follow_up_factor")? as usize,
            law_term_size: n("law_term_size")? as usize,
            law_grid: n("law_grid_max")?,
            law_fuel: n("law_fuel")?,
            law_expansions: n("law_expansions")? as usize,
            law_goal_expansions: n("law_expansions_per_goal")? as usize,
        })
    }
}

/// Outputs on the grid. Unary and binary vectors differ in length.
pub type Behavior = Vec<u64>;

pub enum Rule {
    /// Most separate proved equations.
    Laws,
    /// Most distinct outputs on the grid.
    Variety,
    /// Most calls in one cheapest construction of each new behavior.
    Usage,
    /// Lowest cost.
    Cheapest,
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
    pub score: Option<usize>,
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
    /// Every shortlisted function a scoring rule considered.
    pub scored: String,
    pub library: Arena,
    ids: Vec<FuncId>,
    pub theorems: Vec<Theorem>,
    pub expansions: usize,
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
pub fn behaviors(found: &Found, outputs: &[Option<Behavior>], s: &Settings) -> HashSet<Behavior> {
    let all = found.emitted.iter().zip(outputs);
    let used = all.filter_map(|(&(f, _), out)| {
        out.as_ref()
            .filter(|o| search::uses_all_inputs(o, found.arena.definition(f).arity(), s.grid))
    });
    used.cloned().collect()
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

/// Positions of the highest scores. Ties go to the earlier function, which
/// has the lower cost and then the lower ID.
pub fn best(scores: &[usize], keep: usize) -> Vec<usize> {
    let mut order: Vec<_> = (0..scores.len()).collect();
    order.sort_by_key(|&i| (std::cmp::Reverse(scores[i]), i));
    order.truncate(keep);
    order
}

/// Calls to each listed behavior in one cheapest construction of every new
/// behavior. Called functions are expanded, except those already kept.
fn usage(r: &Round, list: &[usize]) -> Vec<usize> {
    struct Count<'a> {
        r: &'a Round,
        behavior: HashMap<FuncId, &'a Behavior>,
        slot: HashMap<&'a Behavior, usize>,
        counts: Vec<usize>,
    }
    impl Count<'_> {
        fn body(&mut self, f: FuncId) {
            match self.r.found.arena.definition(f) {
                Definition::Direct { body, .. } => self.expr(body),
                Definition::Recursive { base, step, .. } => {
                    self.expr(base);
                    self.expr(step);
                }
            }
        }
        fn expr(&mut self, e: ExprId) {
            let r = self.r;
            match r.found.arena.expr(e) {
                Expr::Zero | Expr::Var(_) => {}
                Expr::Succ(x) => self.expr(*x),
                Expr::Call(f, args) => {
                    if !r.found.kept.contains(f) {
                        let slot = self.behavior.get(f).and_then(|b| self.slot.get(b));
                        if let Some(&i) = slot {
                            self.counts[i] += 1;
                        }
                        self.body(*f);
                    }
                    args.iter().for_each(|&x| self.expr(x));
                }
            }
        }
    }
    let known = r.found.emitted.iter().zip(&r.outputs);
    let mut c = Count {
        r,
        behavior: known
            .filter_map(|(&(f, _), o)| Some((f, o.as_ref()?)))
            .collect(),
        slot: list
            .iter()
            .enumerate()
            .map(|(n, &i)| (r.outputs[i].as_ref().unwrap(), n))
            .collect(),
        counts: vec![0; list.len()],
    };
    for &i in &r.fresh {
        c.body(r.found.emitted[i].0);
    }
    c.counts
}

/// The library with one more function. Library IDs do not change.
fn extended(
    library: &Arena,
    extra: Option<(&Arena, FuncId)>,
) -> Result<(Arena, Option<FuncId>), Fail> {
    let mut a = search::arena();
    for id in library.ids() {
        if search::copy(library, &mut a, id)? != id {
            return Err("library IDs changed".into());
        }
    }
    let f = extra
        .map(|(from, f)| search::copy(from, &mut a, f))
        .transpose()?;
    Ok((a, f))
}

impl Climb {
    /// Score a shortlist. None for rules that do not score.
    fn scores(
        &mut self,
        rule: &Rule,
        r: &Round,
        list: &[usize],
        s: &Settings,
    ) -> Result<Option<Vec<usize>>, Fail> {
        Ok(Some(match rule {
            Rule::Random(_) | Rule::Hand(_) => return Ok(None),
            Rule::Cheapest => vec![0; list.len()],
            Rule::Variety => list
                .iter()
                .map(|&i| r.outputs[i].iter().flatten().collect::<HashSet<_>>().len())
                .collect(),
            Rule::Usage => usage(r, list),
            Rule::Laws => {
                let (library, known) = (&self.library, &self.theorems);
                let one = |n: usize| -> Result<Laws, String> {
                    let f = r.found.emitted[list[n]].0;
                    let run = || {
                        let (mut a, f) = extended(library, Some((&r.found.arena, f)))?;
                        laws::laws(&mut a, f.unwrap(), known, s)
                    };
                    run().map_err(|e: Fail| e.to_string())
                };
                let mut scores = Vec::new();
                for (n, found) in search::parallel(list.len(), one).into_iter().enumerate() {
                    let l = found?;
                    self.expansions += l.expansions;
                    self.scored += &format!(
                        "{}\t{n}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                        self.rounds.len() + 1,
                        l.separate,
                        l.checked.len(),
                        l.tried,
                        l.goals,
                        l.expansions,
                        search::standalone(&r.found.arena, r.found.emitted[list[n]].0)?
                    );
                    scores.push(l.separate);
                }
                scores
            }
        }))
    }

    /// Prove the kept function's laws again, now under its library ID.
    fn learn(&mut self, f: FuncId, s: &Settings) -> Result<(), Fail> {
        let (mut a, _) = extended(&self.library, None)?;
        let found = laws::laws(&mut a, f, &self.theorems, s)?;
        self.theorems.extend(found.checked);
        Ok(())
    }

    /// Repeat one round with a larger budget and the same kept functions.
    pub fn again(
        &self,
        number: usize,
        plain: &HashSet<Behavior>,
        s: &Settings,
    ) -> Result<Round, Fail> {
        let before = |n: usize| self.kept.iter().filter(|k| k.round < n).count();
        let (kept, latest) = (before(number), before(number) - before(number - 1));
        let mut seen = HashSet::new();
        for r in &self.rounds[..number - 1] {
            seen.extend(r.fresh.iter().map(|&i| r.outputs[i].clone().unwrap()));
        }
        round(
            &self.library,
            &self.ids[..kept],
            latest,
            &seen,
            plain,
            s.budget * s.follow_up,
            s,
        )
    }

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

/// Run one arm. `plain` holds every behavior of the search without keeping.
pub fn climb(rule: &Rule, plain: &HashSet<Behavior>, s: &Settings) -> Result<Climb, Fail> {
    let mut c = Climb {
        rounds: vec![],
        kept: vec![],
        scored: String::from(
            "round\tposition\tseparate\tchecked\ttried\tgoals\texpansions\tdefinition\n",
        ),
        library: search::arena(),
        ids: vec![],
        theorems: vec![],
        expansions: 0,
    };
    let mut latest = 0;
    let mut seen: HashSet<Behavior> = HashSet::new();
    let mut random = SplitMix(if let Rule::Random(seed) = rule {
        *seed
    } else {
        0
    });
    // Human references generated so far, copied to the library when first met.
    let mut met: HashMap<&'static str, (FuncId, usize, Behavior)> = HashMap::new();
    for number in 1..=s.rounds {
        let r = round(&c.library, &c.ids, latest, &seen, plain, s.budget, s)?;
        if number < s.rounds {
            let mut picks: Vec<(FuncId, usize, Behavior, &'static str, Option<usize>)> = Vec::new();
            let mut list = r.fresh.clone();
            list.truncate(s.shortlist);
            if let Rule::Hand(wishes) = rule {
                for &i in &r.fresh {
                    let (f, cost) = r.found.emitted[i];
                    let out = r.outputs[i].as_ref().unwrap();
                    let arity = r.found.arena.definition(f).arity();
                    for p in PANEL.iter().filter(|p| wishes.contains(&p.name)) {
                        if !met.contains_key(p.name)
                            && p.fits(out, arity, s.grid)
                            && p.confirms(&r.found.arena, f, p.check_max(s.checks), s.landmark_fuel)
                        {
                            let id = search::copy(&r.found.arena, &mut c.library, f)?;
                            met.insert(p.name, (id, cost, out.clone()));
                        }
                    }
                }
                let ready = wishes
                    .iter()
                    .filter_map(|name| met.get(name).map(|m| (name, m)));
                for (name, (id, cost, out)) in
                    ready.filter(|(_, m)| !c.ids.contains(&m.0)).take(s.keep)
                {
                    picks.push((*id, *cost, out.clone(), name, None));
                }
            } else {
                let scores = c.scores(rule, &r, &list, s)?;
                let chosen: Vec<(usize, Option<usize>)> = match &scores {
                    Some(v) => best(v, s.keep)
                        .into_iter()
                        .map(|n| (list[n], Some(v[n])))
                        .collect(),
                    None => (0..s.keep.min(list.len()))
                        .map(|_| (list.remove(random.below(list.len() as u64) as usize), None))
                        .collect(),
                };
                for (i, score) in chosen {
                    let (f, cost) = r.found.emitted[i];
                    let id = search::copy(&r.found.arena, &mut c.library, f)?;
                    if matches!(rule, Rule::Laws) {
                        c.learn(id, s)?;
                    }
                    picks.push((id, cost, r.outputs[i].clone().unwrap(), "", score));
                }
            }
            latest = picks.len();
            for (id, cost, outputs, note, score) in picks {
                c.ids.push(id);
                let definition = c.library.render(id);
                c.kept.push(Kept {
                    round: number,
                    cost,
                    definition,
                    outputs,
                    note,
                    score,
                });
            }
        }
        seen.extend(r.fresh.iter().map(|&i| r.outputs[i].clone().unwrap()));
        c.rounds.push(r);
    }
    Ok(c)
}

/// The first of two rounds in a row, after round 1, that reach no function of
/// the reference list for the first time. `reached` holds those first rounds.
pub fn stall(reached: &[usize], rounds: usize) -> Option<usize> {
    let quiet = |n: usize| !reached.contains(&n);
    (2..rounds).find(|&n| quiet(n) && quiet(n + 1))
}
