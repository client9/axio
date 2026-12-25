//! Enumeration in cost order, with optional merging of functions and
//! expressions that agree on the test inputs. Costs are those of Experiment 01.
use crate::values::{next, points, tuples, Values, FAIL};
use axio::{Arena, Definition, Expr, ExprId, FuncId};
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};

pub type Fail = Box<dyn std::error::Error>;
pub type Outputs = Vec<u64>;
const NODES: usize = 1_000_000_000;
const BATCH: usize = 1 << 16;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Plain,
    Functions,
    Full,
}

#[derive(Clone, Debug)]
pub struct Limits {
    /// Expressions built plus definitions generated.
    pub effort: usize,
    pub cost: usize,
}

#[derive(Clone, Debug)]
pub struct Tests {
    /// Every input through this must finish.
    pub grid: u64,
    /// Functions merge when they agree on every input through this.
    pub wide: u64,
    pub fuel: u64,
    pub extra: usize,
    pub largest: u64,
    /// Among copies of equal cost, keep the one that takes least work.
    pub thrifty: bool,
    /// Keep the outputs of every distinct function, in the order found.
    pub remember: bool,
}

/// One distinct function on the grid.
pub struct Entry {
    pub id: FuncId,
    pub cost: usize,
    pub work: u64,
    /// Position among the callable functions.
    at: usize,
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Tally {
    pub effort: usize,
    pub expressions: usize,
    pub expressions_kept: usize,
    pub definitions: usize,
    pub failed: usize,
    pub complete: usize,
    pub distinct: usize,
    /// Cost of the definitions now being generated.
    pub cost: usize,
    /// Copies replaced by an equal one that takes less work.
    pub replaced: usize,
}

/// Sees every generated definition that completes on the grid.
pub trait Watch {
    fn see(
        &mut self,
        a: &mut Arena,
        d: Definition,
        outputs: &Outputs,
        t: &Tally,
    ) -> Result<(), Fail>;
}
impl Watch for () {
    fn see(&mut self, _: &mut Arena, _: Definition, _: &Outputs, _: &Tally) -> Result<(), Fail> {
        Ok(())
    }
}

pub struct Search {
    pub arena: Arena,
    pub found: HashMap<(usize, u128), Entry>,
    pub tally: Tally,
    mode: Mode,
    limits: Limits,
    tests: Tests,
    values: Values,
    calls: Vec<(FuncId, usize)>,
    buckets: Vec<Vec<Vec<ExprId>>>,
    points: Vec<Vec<Vec<u64>>>,
    /// Test points on which work is counted, by width. In a recursion step the
    /// last variable is the running result, which is usually the largest.
    counted: Vec<Vec<bool>>,
    grids: [Vec<Vec<u64>>; 2],
    /// Values of kept expressions, by width. Only when expressions merge.
    rows: Vec<HashMap<ExprId, Row>>,
    seen: Vec<HashMap<u128, Seen>>,
    pub remembered: Vec<((usize, u128), Outputs)>,
    /// Definitions merged into each function. Only with `remember`.
    pub copies: HashMap<(usize, u128), Vec<Definition>>,
}

/// Values of an expression on the test points, and the total work.
type Row = (Box<[u64]>, u64);

struct Seen {
    id: ExprId,
    cost: usize,
    at: usize,
}

/// Run jobs on several threads. Results keep the order of the jobs.
pub fn parallel<T: Send>(jobs: usize, work: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get());
    let run = || {
        let mut mine = Vec::new();
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            if i >= jobs {
                return mine;
            }
            mine.push((i, work(i)));
        }
    };
    let mut all: Vec<(usize, T)> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads).map(|_| scope.spawn(run)).collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().unwrap())
            .collect()
    });
    all.sort_unstable_by_key(|x| x.0);
    all.into_iter().map(|x| x.1).collect()
}

/// `parallel` over single items, in blocks.
fn each<A: Sync, T: Send>(items: &[A], work: impl Fn(&A) -> T + Sync) -> Vec<T> {
    let blocks: Vec<_> = items.chunks(256).collect();
    let all = parallel(blocks.len(), |b| {
        blocks[b].iter().map(&work).collect::<Vec<_>>()
    });
    all.into_iter().flatten().collect()
}

pub fn digest(row: &[u64]) -> u128 {
    let (mut a, mut b) = (0xcbf2_9ce4_8422_2325_u64, 0x6c62_272e_07bb_0142_u64);
    for &v in row {
        a = (a ^ v).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        a ^= a >> 29;
        b = (b.rotate_left(23) ^ v).wrapping_mul(0xd6e8_feb8_6659_fd93);
        b ^= b >> 32;
    }
    (u128::from(a) << 64) | u128::from(b)
}

/// Outputs on a grid, last input fastest. None if any input fails.
pub fn outputs(a: &Arena, f: FuncId, max: u64, fuel: u64) -> Option<Outputs> {
    let inputs = tuples(a.definition(f).arity(), max);
    inputs.iter().map(|p| a.eval(f, p, fuel).ok()).collect()
}

/// Outputs of a definition through `wide`, with FAIL where fuel ran out, and
/// the total work. None if any input through `grid` fails.
fn observe(
    a: &Arena,
    v: &Values,
    d: Definition,
    t: &Tests,
    inputs: &[Vec<u64>],
) -> Option<(Outputs, u64)> {
    let mut out = Vec::with_capacity(inputs.len());
    let mut total = 0;
    match d {
        Definition::Direct { body, .. } => {
            for p in inputs {
                let (value, work) = v.expr(a, body, p);
                out.push(value);
                total += 1 + work;
            }
        }
        Definition::Recursive { arity, base, step } => {
            for prefix in tuples(arity - 1, t.wide) {
                let (mut result, work) = v.expr(a, base, &prefix);
                // Work for this input, starting again from the base case.
                let mut spent = 1 + work;
                out.push(result);
                total += spent;
                let mut scope = [prefix.as_slice(), &[0, 0]].concat();
                for i in 0..t.wide {
                    if result != FAIL {
                        scope[arity - 1] = i;
                        scope[arity] = result;
                        let (value, work) = v.expr(a, step, &scope);
                        result = value;
                        spent += 1 + work;
                    }
                    out.push(result);
                    total += spent;
                }
            }
        }
    }
    let bad = |(p, &o): (&Vec<u64>, &u64)| o == FAIL && p.iter().all(|&x| x <= t.grid);
    (!inputs.iter().zip(&out).any(bad)).then_some((out, total))
}

impl Search {
    pub fn run(
        mode: Mode,
        limits: Limits,
        tests: Tests,
        // Functions that cost 1 to call, and the arena that holds them.
        cheap: (&Arena, &[FuncId]),
        watch: &mut impl Watch,
    ) -> Result<Self, Fail> {
        let points: Vec<Vec<Vec<u64>>> = (0..4)
            .map(|w| points(w, tests.grid, tests.extra, tests.largest))
            .collect();
        let last_is_largest = |p: &Vec<u64>| match p.split_last() {
            Some((last, rest)) => rest.iter().all(|x| x < last),
            None => true,
        };
        let counted = points
            .iter()
            .map(|w| w.iter().map(last_is_largest).collect())
            .collect();
        let mut s = Self {
            arena: Arena::new(NODES),
            found: HashMap::new(),
            tally: Tally::default(),
            mode,
            values: Values::new(tests.fuel),
            calls: vec![],
            buckets: vec![vec![vec![]]; 4],
            points,
            counted,
            grids: [tuples(1, tests.wide), tuples(2, tests.wide)],
            rows: vec![HashMap::new(); 4],
            seen: (0..4).map(|_| HashMap::new()).collect(),
            remembered: vec![],
            copies: HashMap::new(),
            limits,
            tests,
        };
        for &f in cheap.1 {
            let id = crate::old::copy(cheap.0, &mut s.arena, f)?;
            s.values.grow(s.arena.ids().len());
            let d = s.arena.definition(id);
            let seen = observe(&s.arena, &s.values, d, &s.tests, &s.grids[d.arity() - 1]);
            let (out, work) = seen.ok_or("a kept function fails")?;
            let at = s.calls.len();
            s.calls.push((id, 1));
            s.found.insert(
                (d.arity(), digest(&out)),
                Entry {
                    id,
                    cost: 1,
                    work,
                    at,
                },
            );
        }
        let mut cost = 1;
        while cost <= s.limits.cost && s.layer(cost, watch)? {
            s.tally.complete = cost;
            cost += 1;
        }
        Ok(s)
    }

    fn left(&self) -> usize {
        self.limits.effort - self.tally.effort
    }

    /// Generate every definition of one cost. False once the effort is spent.
    fn layer(&mut self, k: usize, watch: &mut impl Watch) -> Result<bool, Fail> {
        for width in 0..4 {
            let last = if width == 1 || width == 2 {
                k - 1
            } else {
                k.saturating_sub(2)
            };
            while self.buckets[width].len() <= last {
                if !self.populate(width)? {
                    return Ok(false);
                }
            }
        }
        self.tally.cost = k;
        let mut batch = Vec::with_capacity(BATCH);
        for arity in 1..=2 {
            for i in 0..self.buckets[arity][k - 1].len() {
                let body = self.buckets[arity][k - 1][i];
                batch.push(Definition::Direct { arity, body });
                if batch.len() == BATCH && !self.define(&mut batch, k, watch)? {
                    return Ok(false);
                }
            }
            for b in 1..k - 1 {
                for i in 0..self.buckets[arity - 1][b].len() {
                    let base = self.buckets[arity - 1][b][i];
                    for j in 0..self.buckets[arity + 1][k - 1 - b].len() {
                        let step = self.buckets[arity + 1][k - 1 - b][j];
                        batch.push(Definition::Recursive { arity, base, step });
                        if batch.len() == BATCH && !self.define(&mut batch, k, watch)? {
                            return Ok(false);
                        }
                    }
                }
            }
        }
        self.define(&mut batch, k, watch)
    }

    fn define(
        &mut self,
        batch: &mut Vec<Definition>,
        cost: usize,
        watch: &mut impl Watch,
    ) -> Result<bool, Fail> {
        let enough = batch.len() <= self.left();
        batch.truncate(self.left());
        self.values.grow(self.arena.ids().len());
        let (a, v) = (&self.arena, &self.values);
        let all = each(batch, |&d| {
            observe(a, v, d, &self.tests, &self.grids[d.arity() - 1])
        });
        for (d, out) in batch.drain(..).zip(all) {
            self.tally.effort += 1;
            self.tally.definitions += 1;
            let plain = self.mode == Mode::Plain;
            let Some((out, work)) = out else {
                self.tally.failed += 1;
                if plain {
                    let id = self.arena.define(d)?;
                    self.calls.push((id, cost));
                }
                continue;
            };
            watch.see(&mut self.arena, d, &out, &self.tally)?;
            let key = (d.arity(), digest(&out));
            if let Some(first) = self.found.get_mut(&key) {
                if plain {
                    let id = self.arena.define(d)?;
                    self.calls.push((id, cost));
                } else {
                    if self.tests.remember {
                        self.copies.entry(key).or_default().push(d);
                    }
                    // Nothing is built on a function until its cost is done.
                    if self.tests.thrifty && first.cost == cost && work < first.work {
                        first.id = self.arena.define(d)?;
                        first.work = work;
                        self.calls[first.at].0 = first.id;
                        self.tally.replaced += 1;
                    }
                }
            } else {
                let id = self.arena.define(d)?;
                let at = self.calls.len();
                self.calls.push((id, cost));
                self.found.insert(key, Entry { id, cost, work, at });
                if self.tests.remember {
                    self.remembered.push((key, out));
                }
                self.tally.distinct += 1;
            }
        }
        Ok(enough)
    }

    /// Build the next cost of expressions for one scope width.
    fn populate(&mut self, width: usize) -> Result<bool, Fail> {
        let k = self.buckets[width].len();
        self.buckets[width].push(vec![]);
        let mut batch: Vec<Expr> = Vec::with_capacity(BATCH);
        if k == 1 {
            batch.push(Expr::Zero);
            batch.extend((0..width).map(Expr::Var));
            return self.build(&mut batch, width, k);
        }
        for i in 0..self.buckets[width][k - 1].len() {
            batch.push(Expr::Succ(self.buckets[width][k - 1][i]));
            if batch.len() == BATCH && !self.build(&mut batch, width, k)? {
                return Ok(false);
            }
        }
        for n in 0..self.calls.len() {
            let (f, price) = self.calls[n];
            let arity = self.arena.definition(f).arity();
            if k < 1 + price + arity {
                continue;
            }
            let left = k - 1 - price;
            for first in 1..=left {
                if (arity == 1) != (first == left) {
                    continue;
                }
                for i in 0..self.buckets[width][first].len() {
                    let x = self.buckets[width][first][i];
                    let rest = if arity == 1 {
                        1
                    } else {
                        self.buckets[width][left - first].len()
                    };
                    for j in 0..rest {
                        batch.push(if arity == 1 {
                            Expr::Call(f, [x].into())
                        } else {
                            Expr::Call(f, [x, self.buckets[width][left - first][j]].into())
                        });
                        if batch.len() == BATCH && !self.build(&mut batch, width, k)? {
                            return Ok(false);
                        }
                    }
                }
            }
        }
        self.build(&mut batch, width, k)
    }

    fn build(&mut self, batch: &mut Vec<Expr>, width: usize, k: usize) -> Result<bool, Fail> {
        let enough = batch.len() <= self.left();
        batch.truncate(self.left());
        self.tally.effort += batch.len();
        self.tally.expressions += batch.len();
        if self.mode != Mode::Full {
            for e in batch.drain(..) {
                let id = self.arena.intern(e)?;
                self.buckets[width][k].push(id);
                self.tally.expressions_kept += 1;
            }
            return Ok(enough);
        }
        self.values.grow(self.arena.ids().len());
        let (a, v, rows, points) = (
            &self.arena,
            &self.values,
            &self.rows[width],
            &self.points[width],
        );
        let counted = &self.counted[width];
        let row = |e: &Expr| -> (Row, u128) {
            let flat = counted.iter().filter(|&&c| c).count() as u64;
            let row: Row = match e {
                Expr::Zero => (vec![0; points.len()].into(), flat),
                Expr::Var(j) => (points.iter().map(|p| p[*j]).collect(), flat),
                Expr::Succ(x) => {
                    let (values, work) = &rows[x];
                    (values.iter().map(|&v| next(v)).collect(), work + flat)
                }
                Expr::Call(f, args) => {
                    let args: Vec<_> = args.iter().map(|x| &rows[x]).collect();
                    let mut work = flat + args.iter().map(|r| r.1).sum::<u64>();
                    let mut one = |i: usize| {
                        let mut at = [0; 2];
                        for (at, r) in at.iter_mut().zip(&args) {
                            *at = r.0[i];
                            if *at == FAIL {
                                work += if counted[i] { v.fuel() } else { 0 };
                                return FAIL;
                            }
                        }
                        let (value, w) = v.call(a, *f, &at[..args.len()]);
                        work += if counted[i] { w } else { 0 };
                        value
                    };
                    let values = (0..points.len()).map(&mut one).collect();
                    (values, work)
                }
            };
            let key = digest(&row.0);
            (row, key)
        };
        let all = each(batch, row);
        for (e, (row, key)) in batch.drain(..).zip(all) {
            // Too many failures leave too little to compare.
            let failed = row.0.iter().filter(|&&v| v == FAIL).count();
            if failed == row.0.len() {
                continue;
            }
            let at = self.buckets[width][k].len();
            if 2 * failed <= row.0.len() {
                if let Some(old) = self.seen[width].get_mut(&key) {
                    // Nothing is built on an expression until its cost is done.
                    if self.tests.thrifty && old.cost == k && row.1 < self.rows[width][&old.id].1 {
                        let id = self.arena.intern(e)?;
                        self.rows[width].remove(&old.id);
                        self.rows[width].insert(id, row);
                        self.buckets[width][k][old.at] = id;
                        old.id = id;
                        self.tally.replaced += 1;
                    }
                    continue;
                }
            }
            let id = self.arena.intern(e)?;
            if 2 * failed <= row.0.len() {
                self.seen[width].insert(key, Seen { id, cost: k, at });
            }
            self.rows[width].insert(id, row);
            self.buckets[width][k].push(id);
            self.tally.expressions_kept += 1;
        }
        Ok(enough)
    }
}
