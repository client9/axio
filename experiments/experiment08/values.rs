//! Values of functions and expressions on fixed test inputs. Each call to a
//! function has its own fuel, and results are remembered.
use axio::{Arena, Expr, ExprId, FuncId};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

/// Marks a failed evaluation. It is never a real value here.
pub const FAIL: u64 = u64::MAX;
const SIDE: u64 = 16;
const SHARDS: usize = 256;
type Table = Box<[AtomicU64]>;
type Shard = Mutex<HashMap<(usize, u64, u64), u64>>;

pub struct Values {
    fuel: u64,
    /// Results for small inputs, by function. Zero means not yet known.
    small: Vec<OnceLock<Table>>,
    large: Vec<Shard>,
}

impl Values {
    pub fn new(fuel: u64) -> Self {
        Self {
            fuel,
            small: Vec::new(),
            large: (0..SHARDS).map(|_| Mutex::default()).collect(),
        }
    }

    /// Make room for functions defined since the last call.
    pub fn grow(&mut self, functions: usize) {
        self.small.resize_with(functions, OnceLock::new);
    }

    pub fn call(&self, a: &Arena, f: FuncId, args: &[u64]) -> u64 {
        let run = || a.eval(f, args, self.fuel).unwrap_or(FAIL);
        let (x, y) = (args[0], args.get(1).copied().unwrap_or(0));
        if x < SIDE && y < SIDE {
            let size = if args.len() == 1 { SIDE } else { SIDE * SIDE };
            let new = || (0..size).map(|_| AtomicU64::new(0)).collect();
            let table = self.small[f.index()].get_or_init(new);
            let slot = &table[(y * SIDE + x) as usize];
            // Stored plus one. FAIL wraps to zero, so it takes FAIL's place.
            match slot.load(Ordering::Relaxed) {
                0 => {
                    let v = run();
                    slot.store(if v == FAIL { FAIL } else { v + 1 }, Ordering::Relaxed);
                    v
                }
                FAIL => FAIL,
                v => v - 1,
            }
        } else {
            let key = (f.index(), x, y);
            let mix = (key.0 as u64 ^ x.rotate_left(20) ^ y.rotate_left(40))
                .wrapping_mul(0x9e37_79b9_7f4a_7c15);
            let shard = &self.large[(mix >> 56) as usize % SHARDS];
            if let Some(&v) = shard.lock().unwrap().get(&key) {
                return v;
            }
            let v = run();
            shard.lock().unwrap().insert(key, v);
            v
        }
    }

    pub fn expr(&self, a: &Arena, e: ExprId, scope: &[u64]) -> u64 {
        match a.expr(e) {
            Expr::Zero => 0,
            Expr::Var(j) => scope[*j],
            Expr::Succ(x) => next(self.expr(a, *x, scope)),
            Expr::Call(f, args) => {
                let mut v = [0; 2];
                for (v, &x) in v.iter_mut().zip(args) {
                    *v = self.expr(a, x, scope);
                    if *v == FAIL {
                        return FAIL;
                    }
                }
                self.call(a, *f, &v[..args.len()])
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
