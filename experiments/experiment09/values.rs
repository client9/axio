//! Values of functions and expressions on fixed test inputs. Each call to a
//! function has its own fuel, and results are remembered with the work they took.
use axio::{Arena, Definition, Expr, ExprId, FuncId};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

/// Marks a failed evaluation. It is never a real value here.
pub const FAIL: u64 = u64::MAX;
const SIDE: u64 = 16;
const SHARDS: usize = 256;
type Table = Box<[AtomicU64]>;
type Shard = Mutex<HashMap<(usize, u64, u64), Costed>>;

/// A value and the fuel its evaluation used. A failure uses all of it.
pub type Costed = (u64, u64);

pub struct Values {
    fuel: u64,
    /// Results for small inputs, by function: value, then work. A zero value
    /// means not yet known.
    small: Vec<OnceLock<Table>>,
    large: Vec<Shard>,
}

/// The library's evaluator, with the same charges, keeping the count.
struct Meter<'a> {
    arena: &'a Arena,
    left: u64,
}

impl Meter<'_> {
    fn charge(&mut self) -> Option<()> {
        self.left = self.left.checked_sub(1)?;
        Some(())
    }

    fn function(&mut self, f: FuncId, args: &[u64]) -> Option<u64> {
        self.charge()?;
        match self.arena.definition(f) {
            Definition::Direct { body, .. } => self.expression(body, args),
            Definition::Recursive { base, step, arity } => {
                let (&count, prefix) = args.split_last()?;
                let mut result = self.expression(base, prefix)?;
                let mut scope = [0; 3];
                scope[..arity - 1].copy_from_slice(prefix);
                for i in 0..count {
                    self.charge()?;
                    scope[arity - 1] = i;
                    scope[arity] = result;
                    result = self.expression(step, &scope[..=arity])?;
                }
                Some(result)
            }
        }
    }

    fn expression(&mut self, e: ExprId, scope: &[u64]) -> Option<u64> {
        self.charge()?;
        match self.arena.expr(e) {
            Expr::Zero => Some(0),
            Expr::Var(j) => Some(scope[*j]),
            Expr::Succ(x) => self.expression(*x, scope)?.checked_add(1),
            Expr::Call(f, args) => {
                let mut v = [0; 2];
                for (v, &x) in v.iter_mut().zip(args) {
                    *v = self.expression(x, scope)?;
                }
                self.function(*f, &v[..args.len()])
            }
        }
    }
}

impl Values {
    pub fn new(fuel: u64) -> Self {
        Self {
            fuel,
            small: Vec::new(),
            large: (0..SHARDS).map(|_| Mutex::default()).collect(),
        }
    }

    pub fn fuel(&self) -> u64 {
        self.fuel
    }

    /// Make room for functions defined since the last call.
    pub fn grow(&mut self, functions: usize) {
        self.small.resize_with(functions, OnceLock::new);
    }

    fn run(&self, a: &Arena, f: FuncId, args: &[u64]) -> Costed {
        let mut m = Meter {
            arena: a,
            left: self.fuel,
        };
        match m.function(f, args) {
            Some(v) => (v, self.fuel - m.left),
            None => (FAIL, self.fuel),
        }
    }

    pub fn call(&self, a: &Arena, f: FuncId, args: &[u64]) -> Costed {
        let (x, y) = (args[0], args.get(1).copied().unwrap_or(0));
        if x < SIDE && y < SIDE {
            let size = if args.len() == 1 { SIDE } else { SIDE * SIDE };
            let new = || (0..2 * size).map(|_| AtomicU64::new(0)).collect();
            let table = self.small[f.index()].get_or_init(new);
            let at = 2 * (y * SIDE + x) as usize;
            let (slot, spent) = (&table[at], &table[at + 1]);
            // Stored plus one. FAIL wraps to zero, so it takes FAIL's place.
            // Work is written first, so a known value has its work ready.
            match slot.load(Ordering::Acquire) {
                0 => {
                    let (v, w) = self.run(a, f, args);
                    spent.store(w, Ordering::Relaxed);
                    slot.store(if v == FAIL { FAIL } else { v + 1 }, Ordering::Release);
                    (v, w)
                }
                FAIL => (FAIL, self.fuel),
                v => (v - 1, spent.load(Ordering::Relaxed)),
            }
        } else {
            let key = (f.index(), x, y);
            let mix = (key.0 as u64 ^ x.rotate_left(20) ^ y.rotate_left(40))
                .wrapping_mul(0x9e37_79b9_7f4a_7c15);
            let shard = &self.large[(mix >> 56) as usize % SHARDS];
            if let Some(&v) = shard.lock().unwrap().get(&key) {
                return v;
            }
            let v = self.run(a, f, args);
            shard.lock().unwrap().insert(key, v);
            v
        }
    }

    pub fn expr(&self, a: &Arena, e: ExprId, scope: &[u64]) -> Costed {
        match a.expr(e) {
            Expr::Zero => (0, 1),
            Expr::Var(j) => (scope[*j], 1),
            Expr::Succ(x) => {
                let (v, w) = self.expr(a, *x, scope);
                (next(v), w + 1)
            }
            Expr::Call(f, args) => {
                let (mut v, mut work) = ([0; 2], 1);
                for (v, &x) in v.iter_mut().zip(args) {
                    let (got, w) = self.expr(a, x, scope);
                    *v = got;
                    work += w;
                    if got == FAIL {
                        return (FAIL, work);
                    }
                }
                let (got, w) = self.call(a, *f, &v[..args.len()]);
                (got, work + w)
            }
        }
    }
}

pub fn next(v: u64) -> u64 {
    v.saturating_add(1)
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
    pub fn below(&mut self, n: u64) -> u64 {
        loop {
            let x = self.next();
            if x < u64::MAX - u64::MAX % n {
                return x % n;
            }
        }
    }
}

/// Every tuple through `max`, last input fastest.
pub fn tuples(width: usize, max: u64) -> Vec<Vec<u64>> {
    (0..width).fold(vec![vec![]], |all, _| {
        let longer = |p: Vec<u64>| (0..=max).map(move |v| [p.clone(), vec![v]].concat());
        all.into_iter().flat_map(longer).collect()
    })
}

/// Test inputs for expressions of one width: a full small grid, then fixed
/// points with larger values.
pub fn points(width: usize, grid: u64, extra: usize, largest: u64) -> Vec<Vec<u64>> {
    let mut all = tuples(width, grid);
    if width > 0 {
        let mut r = SplitMix(width as u64);
        all.extend((0..extra).map(|_| (0..width).map(|_| r.below(largest + 1)).collect()));
    }
    all
}
