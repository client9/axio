//! Rank the shapes of the largest size. Every shape-ordered arm draws from
//! the same shuffled lists, so the ranking is the only difference.
use super::{
    order::{Arm, Check, Random},
    pool::Pool,
    settings::Settings,
    Result,
};
use std::cmp::Reverse;
use std::collections::HashSet;

pub struct Shape {
    pub stratum: usize,
    pub score: usize,
    /// Candidates in the shared shuffled order.
    pub members: Vec<usize>,
}

pub struct Split {
    /// Smaller sizes, by size and then key.
    pub shared: Vec<usize>,
    /// The largest size in key order.
    pub largest: Vec<usize>,
    pub shapes: Vec<Shape>,
}

impl Split {
    pub fn new(pool: &Pool, support: &[usize], seed: u64) -> Self {
        let size = |i: usize| pool.candidates[i].size;
        let max = pool.candidates.iter().map(|c| c.size).max().unwrap_or(0);
        let (largest, mut shared): (Vec<_>, Vec<_>) =
            (0..pool.candidates.len()).partition(|&i| size(i) == max);
        shared.sort_by_key(|&i| (size(i), i));
        let mut members = vec![vec![]; pool.strata.len()];
        for &i in &largest {
            members[pool.candidates[i].stratum].push(i);
        }
        let mut random = Random(seed);
        let shapes = members
            .into_iter()
            .enumerate()
            .filter(|(_, m)| !m.is_empty())
            .map(|(stratum, mut members)| {
                random.shuffle(&mut members);
                Shape {
                    stratum,
                    score: members.iter().map(|&i| support[i]).max().unwrap_or(0),
                    members,
                }
            })
            .collect();
        Self {
            shared,
            largest,
            shapes,
        }
    }
}

/// Visit the ranking repeatedly, taking at most `quota` from each shape.
pub fn passes(shapes: &[Shape], ranking: &[usize], quota: usize) -> Vec<usize> {
    let longest = shapes.iter().map(|s| s.members.len()).max().unwrap_or(0);
    (0..longest.div_ceil(quota))
        .flat_map(|pass| {
            ranking.iter().flat_map(move |&s| {
                let m = &shapes[s].members;
                let start = (pass * quota).min(m.len());
                m[start..(start + quota).min(m.len())].iter().copied()
            })
        })
        .collect()
}

/// A random permutation, then a stable sort. Ties keep their random order.
pub fn ranking(shapes: &[Shape], seed: u64, value: impl Fn(&Shape) -> usize) -> Vec<usize> {
    let mut ids: Vec<_> = (0..shapes.len()).collect();
    Random(seed).shuffle(&mut ids);
    ids.sort_by_key(|&i| Reverse(value(&shapes[i])));
    ids
}

/// The key baseline comes first, then learned, frequent and random arms.
pub fn arms(split: &Split, s: &Settings) -> Vec<Arm> {
    let mut arms = vec![Arm {
        name: "key".into(),
        order: split.largest.clone(),
    }];
    let mut add = |name: &str, (seed, runs): (u64, u64), value: &dyn Fn(&Shape) -> usize| {
        for k in 0..runs {
            let rank = ranking(&split.shapes, seed + k, value);
            arms.push(Arm {
                name: format!("{name}-{k:02}"),
                order: passes(&split.shapes, &rank, s.quota),
            });
        }
    };
    add("learned", s.learned, &|x| x.score);
    add("frequent", s.frequent, &|x| x.members.len());
    add("random", s.random, &|_| 0);
    arms
}

pub fn validate(split: &Split, arms: &[Arm]) -> Result<()> {
    let expected: HashSet<_> = split.largest.iter().collect();
    for a in arms {
        let ids: HashSet<_> = a.order.iter().collect();
        if a.order.len() != expected.len() || ids != expected {
            return Err(format!("{} is not a permutation of the largest size", a.name).into());
        }
    }
    Ok(())
}

pub fn kind(name: &str) -> &str {
    name.split('-').next().unwrap_or(name)
}

/// Report the worst learned pair for each control and window.
pub fn stop_checks(split: &Split, arms: &[Arm], s: &Settings) -> Vec<Check> {
    let n = split.shapes.len();
    let matched = split.shapes.iter().filter(|x| x.score > 0).count();
    let mut checks = vec![
        Check {
            name: "largest_size_candidates".into(),
            value: split.largest.len(),
            limit: format!("at least {}", s.largest),
            pass: split.largest.len() >= s.largest,
        },
        Check {
            name: "matched_shapes".into(),
            value: matched,
            limit: format!("{}% to {}% of {n}", s.matched.0, s.matched.1),
            pass: matched * 100 >= s.matched.0 * n && matched * 100 <= s.matched.1 * n,
        },
    ];
    for window in s.windows {
        let first = |a: &Arm| -> HashSet<usize> { a.order.iter().take(window).copied().collect() };
        let learned: Vec<_> = arms
            .iter()
            .filter(|a| kind(&a.name) == "learned")
            .map(first)
            .collect();
        for control in ["random", "frequent", "key"] {
            let worst = arms
                .iter()
                .filter(|a| kind(&a.name) == control)
                .map(first)
                .flat_map(|c| {
                    learned
                        .iter()
                        .map(|l| l.intersection(&c).count())
                        .collect::<Vec<_>>()
                })
                .max()
                .unwrap_or(window);
            checks.push(Check {
                name: format!("overlap_{control}_{window}"),
                value: worst,
                limit: format!("at most {}% of {window}", s.overlap),
                pass: worst * 100 <= s.overlap * window,
            });
        }
    }
    checks
}
