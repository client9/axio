//! Arms are permutations of one pool. The learned schedule fixes the size and
//! shape at every position of the schedule controls.
use super::{plan::Plan, pool::Pool};
use std::cmp::Reverse;
use std::collections::{HashSet, VecDeque};

pub struct Arm {
    pub name: String,
    pub order: Vec<usize>,
}

pub struct Random(pub u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
        x ^ (x >> 31)
    }

    // Rejection sampling removes modulo bias.
    pub fn shuffle(&mut self, ids: &mut [usize]) {
        for i in (1..ids.len()).rev() {
            let n = (i + 1) as u64;
            loop {
                let x = self.next();
                if x >= n.wrapping_neg() % n {
                    ids.swap(i, (x % n) as usize);
                    break;
                }
            }
        }
    }
}

pub fn size(pool: &Pool) -> Arm {
    let mut order: Vec<_> = (0..pool.candidates.len()).collect();
    order.sort_by_key(|&i| (pool.candidates[i].size, i));
    Arm {
        name: "size".into(),
        order,
    }
}

pub fn uniform(n: usize, seed: u64) -> Arm {
    let mut order: Vec<_> = (0..n).collect();
    Random(seed).shuffle(&mut order);
    Arm {
        name: format!("uniform-{seed}"),
        order,
    }
}

pub fn learned(pool: &Pool, support: &[usize]) -> Arm {
    let mut order: Vec<_> = (0..pool.candidates.len()).collect();
    order.sort_by_key(|&i| (pool.candidates[i].size, Reverse(support[i]), i));
    Arm {
        name: "learned".into(),
        order,
    }
}

/// Descriptive arm only. It gives up the small lemmas that size order builds.
pub fn support_first(pool: &Pool, support: &[usize]) -> Arm {
    let mut order: Vec<_> = (0..pool.candidates.len()).collect();
    order.sort_by_key(|&i| (Reverse(support[i]), pool.candidates[i].size, i));
    Arm {
        name: "support-first".into(),
        order,
    }
}

/// These arms finish every size before starting the next one.
pub fn by_size(name: &str) -> bool {
    name == "size" || name == "learned" || name.starts_with("schedule")
}

/// Visit the strata of `leader` in sequence. Each stratum is filled in key
/// order, or in an order drawn stratum by stratum from one random stream.
pub fn scheduled(pool: &Pool, leader: &Arm, seed: Option<u64>) -> Arm {
    let mut strata = vec![vec![]; pool.strata.len()];
    for (i, c) in pool.candidates.iter().enumerate() {
        strata[c.stratum].push(i);
    }
    if let Some(seed) = seed {
        let mut random = Random(seed);
        for s in &mut strata {
            random.shuffle(s);
        }
    }
    let mut strata: Vec<VecDeque<_>> = strata.into_iter().map(Into::into).collect();
    Arm {
        name: seed.map_or("schedule-ordered".into(), |s| format!("schedule-{s}")),
        order: leader
            .order
            .iter()
            .map(|&i| {
                strata[pool.candidates[i].stratum]
                    .pop_front()
                    .expect("equal strata")
            })
            .collect(),
    }
}

/// Size baseline first, learned guidance second, then the controls and the
/// secondary arm.
pub fn arms(pool: &Pool, support: &[usize], plan: &Plan) -> Vec<Arm> {
    let guide = learned(pool, support);
    let mut arms = vec![size(pool)];
    let mut controls = vec![scheduled(pool, &guide, None)];
    controls.extend((0..plan.seeds).map(|s| scheduled(pool, &guide, Some(s))));
    arms.push(guide);
    arms.extend(controls);
    arms.extend((0..plan.seeds).map(|s| uniform(pool.candidates.len(), s)));
    arms.push(support_first(pool, support));
    arms
}

/// Recheck the defining properties on the orders that will actually run.
pub fn validate(pool: &Pool, arms: &[Arm]) -> super::Result<()> {
    let n = pool.candidates.len();
    let stratum = |i: usize| pool.candidates[i].stratum;
    for arm in arms {
        let distinct: HashSet<_> = arm.order.iter().filter(|&&i| i < n).collect();
        if arm.order.len() != n || distinct.len() != n {
            return Err(format!("{} is not a permutation", arm.name).into());
        }
        let size = |i: usize| pool.candidates[i].size;
        if by_size(&arm.name) && arm.order.windows(2).any(|w| size(w[0]) > size(w[1])) {
            return Err(format!("{} leaves size order", arm.name).into());
        }
        if arm.name.starts_with("schedule")
            && arm
                .order
                .iter()
                .zip(&arms[1].order)
                .any(|(&a, &b)| stratum(a) != stratum(b))
        {
            return Err(format!("{} leaves the learned schedule", arm.name).into());
        }
    }
    Ok(())
}

pub struct Check {
    pub name: String,
    pub value: usize,
    pub limit: String,
    pub pass: bool,
}

/// Conditions required before any proof search. Arms in size order agree on
/// the set taken from every completed size, so compare them inside the largest.
pub fn stop_checks(support: &[usize], sizes: &[usize], arms: &[Arm], plan: &Plan) -> Vec<Check> {
    let n = support.len();
    let largest = sizes.iter().max().copied().unwrap_or(0);
    let available = sizes.iter().filter(|&&s| s == largest).count();
    let matched = support.iter().filter(|&&s| s > 0).count();
    let mut checks = vec![
        Check {
            name: "largest_size_candidates".into(),
            value: available,
            limit: format!("at least {}", plan.window),
            pass: available >= plan.window,
        },
        Check {
            name: "template_matches".into(),
            value: matched,
            limit: format!("{}% to {}% of {n}", plan.match_min, plan.match_max),
            pass: matched * 100 >= plan.match_min * n && matched * 100 <= plan.match_max * n,
        },
    ];
    let first = |a: &Arm| -> HashSet<usize> {
        let last = a.order.iter().filter(|&&i| sizes[i] == largest);
        last.take(plan.window).copied().collect()
    };
    let guide = first(&arms[1]);
    for arm in arms
        .iter()
        .filter(|a| a.name == "size" || a.name.starts_with("schedule"))
    {
        let shared = first(arm).intersection(&guide).count();
        checks.push(Check {
            name: format!("overlap_{}", arm.name),
            value: shared,
            limit: format!("at most {} of {}", plan.overlap, plan.window),
            pass: shared <= plan.overlap,
        });
    }
    checks
}
