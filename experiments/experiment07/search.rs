//! One round of search. Kept functions are called at a price of one, every
//! other function at its own cost. The library stores and evaluates syntax.
use axio::{Arena, Definition, Expr, ExprId, FuncId};
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};

pub type Fail = Box<dyn std::error::Error>;
const NODES: usize = 200_000_000;

pub fn arena() -> Arena {
    Arena::new(NODES)
}

/// Copy a definition and everything it calls into another arena.
pub fn copy(from: &Arena, to: &mut Arena, id: FuncId) -> Result<FuncId, Fail> {
    fn expr(from: &Arena, to: &mut Arena, e: ExprId) -> Result<ExprId, Fail> {
        let new = match from.expr(e) {
            Expr::Zero => Expr::Zero,
            Expr::Var(j) => Expr::Var(*j),
            Expr::Succ(x) => Expr::Succ(expr(from, to, *x)?),
            Expr::Call(f, args) => {
                let f = copy(from, to, *f)?;
                let args: Result<Vec<_>, _> = args.iter().map(|&x| expr(from, to, x)).collect();
                Expr::Call(f, args?.into())
            }
        };
        Ok(to.intern(new)?)
    }
    let def = match from.definition(id) {
        Definition::Direct { arity, body } => Definition::Direct {
            arity,
            body: expr(from, to, body)?,
        },
        Definition::Recursive { arity, base, step } => Definition::Recursive {
            arity,
            base: expr(from, to, base)?,
            step: expr(from, to, step)?,
        },
    };
    Ok(to.define(def)?)
}

pub struct Found {
    pub arena: Arena,
    /// Definitions in the order generated, with their prices.
    pub emitted: Vec<(FuncId, usize)>,
    /// Kept functions, as numbered in this arena.
    pub kept: Vec<FuncId>,
    /// The largest cost whose definitions were all generated.
    pub complete: usize,
}

struct Search {
    found: Found,
    /// Callable functions with their prices, in order of preference.
    calls: Vec<(FuncId, usize)>,
    /// Expressions by scope width and cost.
    buckets: Vec<Vec<Vec<ExprId>>>,
    budget: usize,
}

pub fn search(library: &Arena, kept: &[FuncId], budget: usize) -> Result<Found, Fail> {
    let mut a = arena();
    let ids: Result<Vec<_>, Fail> = kept.iter().map(|&f| copy(library, &mut a, f)).collect();
    let kept = ids?;
    let mut s = Search {
        calls: kept.iter().map(|&f| (f, 1)).collect(),
        found: Found {
            arena: a,
            emitted: Vec::with_capacity(budget),
            kept,
            complete: 0,
        },
        buckets: vec![vec![Vec::new()]; 4],
        budget,
    };
    let mut cost = 1;
    while s.layer(cost)? {
        s.found.complete = cost;
        cost += 1;
    }
    Ok(s.found)
}

impl Search {
    /// Generate every definition of one cost. False once the budget is spent.
    fn layer(&mut self, k: usize) -> Result<bool, Fail> {
        for width in 0..4 {
            let last = if width == 1 || width == 2 {
                k - 1
            } else {
                k.saturating_sub(2)
            };
            while self.buckets[width].len() <= last {
                self.populate(width)?;
            }
        }
        for arity in 1..=2 {
            for i in 0..self.buckets[arity][k - 1].len() {
                let body = self.buckets[arity][k - 1][i];
                if !self.emit(Definition::Direct { arity, body }, k)? {
                    return Ok(false);
                }
            }
            for b in 1..k - 1 {
                for i in 0..self.buckets[arity - 1][b].len() {
                    let base = self.buckets[arity - 1][b][i];
                    for j in 0..self.buckets[arity + 1][k - 1 - b].len() {
                        let step = self.buckets[arity + 1][k - 1 - b][j];
                        if !self.emit(Definition::Recursive { arity, base, step }, k)? {
                            return Ok(false);
                        }
                    }
                }
            }
        }
        Ok(true)
    }

    fn emit(&mut self, def: Definition, cost: usize) -> Result<bool, Fail> {
        if self.found.emitted.len() == self.budget {
            return Ok(false);
        }
        let id = self.found.arena.define(def)?;
        self.found.emitted.push((id, cost));
        if !self.found.kept.contains(&id) {
            self.calls.push((id, cost));
        }
        Ok(true)
    }

    fn populate(&mut self, width: usize) -> Result<(), Fail> {
        let a = &mut self.found.arena;
        let row = &mut self.buckets[width];
        let k = row.len();
        let mut out = Vec::new();
        if k == 1 {
            out.push(a.intern(Expr::Zero)?);
            for j in 0..width {
                out.push(a.intern(Expr::Var(j))?);
            }
        } else if k > 1 {
            for &x in &row[k - 1] {
                out.push(a.intern(Expr::Succ(x))?);
            }
            for &(f, price) in &self.calls {
                let arity = a.definition(f).arity();
                if k < 1 + price + arity {
                    continue;
                }
                let left = k - 1 - price;
                if arity == 1 {
                    for &x in &row[left] {
                        out.push(a.intern(Expr::Call(f, [x].into()))?);
                    }
                } else {
                    for first in 1..left {
                        for &x in &row[first] {
                            for &y in &row[left - first] {
                                out.push(a.intern(Expr::Call(f, [x, y].into()))?);
                            }
                        }
                    }
                }
            }
        }
        row.push(out);
        Ok(())
    }
}

/// Outputs on the grid, last input fastest. None if any input fails.
pub fn outputs(a: &Arena, f: FuncId, max: u64, fuel: u64) -> Option<Vec<u64>> {
    let run = |input: &[u64]| a.eval(f, input, fuel).ok();
    if a.definition(f).arity() == 1 {
        (0..=max).map(|x| run(&[x])).collect()
    } else {
        (0..=max)
            .flat_map(|x| (0..=max).map(move |y| [x, y]))
            .map(|p| run(&p))
            .collect()
    }
}

/// A definition with everything it calls, renumbered from zero. The last
/// entry is the definition itself.
pub fn standalone(a: &Arena, f: FuncId) -> Result<String, Fail> {
    let mut own = arena();
    copy(a, &mut own, f)?;
    let texts: Vec<_> = own.ids().map(|id| own.render(id)).collect();
    Ok(texts.join(" ; "))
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

/// Evaluate every definition. The order is fixed.
pub fn observe(found: &Found, max: u64, fuel: u64) -> Vec<Option<Vec<u64>>> {
    const BLOCK: usize = 64;
    let blocks: Vec<_> = found.emitted.chunks(BLOCK).collect();
    let one = |i: usize| -> Vec<_> {
        blocks[i]
            .iter()
            .map(|&(f, _)| outputs(&found.arena, f, max, fuel))
            .collect()
    };
    parallel(blocks.len(), one).concat()
}

/// Whether the outputs change with every input somewhere on the grid.
pub fn uses_all_inputs(outputs: &[u64], arity: usize, max: u64) -> bool {
    let side = max as usize + 1;
    if arity == 1 {
        return outputs.iter().any(|v| *v != outputs[0]);
    }
    let differs = |f: &dyn Fn(usize, usize) -> usize| {
        (0..side).any(|i| (1..side).any(|j| outputs[f(i, j)] != outputs[f(i, 0)]))
    };
    differs(&|i, j| i * side + j) && differs(&|i, j| j * side + i)
}

/// Definitions that call one of the targets, directly or through others.
pub struct Reach<'a> {
    arena: &'a Arena,
    targets: &'a [FuncId],
    memo: HashMap<FuncId, bool>,
}

impl<'a> Reach<'a> {
    pub fn new(arena: &'a Arena, targets: &'a [FuncId]) -> Self {
        Self {
            arena,
            targets,
            memo: HashMap::new(),
        }
    }

    pub fn calls(&mut self, f: FuncId) -> bool {
        if let Some(&known) = self.memo.get(&f) {
            return known;
        }
        let found = match self.arena.definition(f) {
            Definition::Direct { body, .. } => self.expr(body),
            Definition::Recursive { base, step, .. } => self.expr(base) || self.expr(step),
        };
        self.memo.insert(f, found);
        found
    }

    fn expr(&mut self, e: ExprId) -> bool {
        match self.arena.expr(e) {
            Expr::Zero | Expr::Var(_) => false,
            Expr::Succ(x) => self.expr(*x),
            Expr::Call(f, args) => {
                self.targets.contains(f) || self.calls(*f) || args.iter().any(|&x| self.expr(x))
            }
        }
    }
}
