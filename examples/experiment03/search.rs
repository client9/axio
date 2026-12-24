use super::terms::{points, Language, Samples, Term, Value, FUEL};
use std::collections::{HashMap, HashSet};

pub type Pair = (usize, usize);

pub struct Partition {
    pub groups: Vec<Vec<usize>>,
    pub membership: Vec<Option<usize>>,
}

impl Partition {
    pub fn new(samples: &Samples, small: bool) -> Self {
        let mut groups: Vec<Vec<usize>> = Vec::new();
        let mut index = HashMap::new();
        let mut membership = vec![];
        for (id, row) in samples.values.iter().enumerate() {
            let values: Option<Vec<_>> = if small {
                samples.small.iter().map(|&i| row[i].ok()).collect()
            } else {
                row.iter().map(|r| r.ok()).collect()
            };
            membership.push(values.map(|values| {
                let bucket = *index.entry(values).or_insert_with(|| {
                    groups.push(Vec::new());
                    groups.len() - 1
                });
                groups[bucket].push(id);
                groups[bucket][0]
            }));
        }
        Self { groups, membership }
    }

    pub fn pairs(&self) -> impl Iterator<Item = Pair> + '_ {
        self.membership.iter().enumerate().flat_map(move |(i, g)| {
            // Look up the members via the first term's ID.
            let group = g.and_then(|first| self.groups.binary_search_by_key(&first, |v| v[0]).ok());
            let ids = group.map_or(&[][..], |k| self.groups[k].as_slice());
            ids[ids.partition_point(|&j| j <= i)..]
                .iter()
                .map(move |&j| (i, j))
        })
    }
    pub fn count(&self) -> usize {
        self.groups
            .iter()
            .map(|v| v.len() * (v.len() - 1) / 2)
            .sum()
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Outcome {
    Survived,
    Refuted([u64; 3], u64, u64),
    Unresolved([u64; 3], Value, Value),
}
impl Outcome {
    pub fn status(&self) -> &'static str {
        match self {
            Self::Survived => "survived",
            Self::Refuted(..) => "refuted",
            Self::Unresolved(..) => "unresolved",
        }
    }
}

pub fn compare(points: &[[u64; 3]], lhs: &[Value], rhs: &[Value]) -> Outcome {
    assert_eq!(points.len(), lhs.len());
    assert_eq!(points.len(), rhs.len());
    let mut outcome = Outcome::Survived;
    for ((&p, &l), &r) in points.iter().zip(lhs).zip(rhs) {
        match (l, r) {
            (Ok(x), Ok(y)) if x != y => return Outcome::Refuted(p, x, y),
            (Ok(_), Ok(_)) => {}
            _ if outcome == Outcome::Survived => outcome = Outcome::Unresolved(p, l, r),
            _ => {}
        }
    }
    outcome
}

pub fn canonical(terms: &[Term], (a, b): Pair) -> Pair {
    let text = |id: usize| terms[id].text.as_str();
    terms[a]
        .renamed
        .iter()
        .zip(terms[b].renamed)
        .map(|(&x, y)| if text(x) < text(y) { (x, y) } else { (y, x) })
        .min_by_key(|&(x, y)| (text(x), text(y)))
        .unwrap()
}

pub struct Candidate {
    pub key: Pair,
    pub multiplicity: usize,
    pub size: usize,
    pub variables: u32,
    pub diversity: usize,
    pub saving: i64,
}

pub fn candidates(terms: &[Term], s: &Samples, groups: &Partition) -> Vec<Candidate> {
    let mut counts = HashMap::new();
    for pair in groups.pairs() {
        *counts.entry(canonical(terms, pair)).or_insert(0) += 1;
    }
    let diversity: Vec<_> = s
        .values
        .iter()
        .map(|row| row.iter().flatten().collect::<HashSet<_>>().len())
        .collect();
    let mut pool: Vec<_> = counts
        .into_iter()
        .map(|((a, b), multiplicity)| {
            let (x, y) = (&terms[a], &terms[b]);
            let (large, small) = if x.size > y.size { (x, y) } else { (y, x) };
            let size = x.size + y.size;
            let saving = if large.size > small.size && small.variables & !large.variables == 0 {
                ((large.size - small.size) * large.uses) as i64 - size as i64
            } else {
                0
            };
            Candidate {
                key: (a, b),
                multiplicity,
                size,
                variables: (x.variables | y.variables).count_ones(),
                diversity: diversity[a],
                saving,
            }
        })
        .collect();
    pool.sort_unstable_by(|x, y| {
        terms[x.key.0]
            .text
            .cmp(&terms[y.key.0].text)
            .then_with(|| terms[x.key.1].text.cmp(&terms[y.key.1].text))
    });
    pool
}

// SplitMix64 with rejection sampling for an unbiased Fisher-Yates shuffle.
fn shuffle(ids: &mut [usize], mut state: u64) {
    for i in (1..ids.len()).rev() {
        let n = (i + 1) as u64;
        loop {
            state = state.wrapping_add(0x9e3779b97f4a7c15);
            let mut x = state;
            x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
            x ^= x >> 31;
            if x >= n.wrapping_neg() % n {
                ids.swap(i, (x % n) as usize);
                break;
            }
        }
    }
}

pub const LIMIT: usize = 100;
pub struct Ranking {
    pub policy: String,
    pub order: Vec<usize>,
}
pub fn rank(pool: &[Candidate]) -> Vec<Ranking> {
    use std::cmp::Reverse;
    // Candidate IDs are already sorted by the canonical pair of strings.
    let mut rankings = Vec::new();
    let mut order: Vec<_> = (0..pool.len()).collect();
    order.sort_unstable_by_key(|&i| (pool[i].size, i));
    rankings.push(Ranking {
        policy: "simplicity".into(),
        order: order.clone(),
    });
    order.sort_unstable_by_key(|&i| {
        let c = &pool[i];
        (Reverse(c.variables), Reverse(c.diversity), c.size, i)
    });
    rankings.push(Ranking {
        policy: "generality".into(),
        order: order.clone(),
    });
    order.sort_unstable_by_key(|&i| (Reverse(pool[i].saving), pool[i].size, i));
    rankings.push(Ranking {
        policy: "compression".into(),
        order,
    });
    for seed in 0..10 {
        let mut order: Vec<_> = (0..pool.len()).collect();
        shuffle(&mut order, seed);
        rankings.push(Ranking {
            policy: format!("uniform_{seed}"),
            order,
        });
    }
    rankings
}

pub struct Validation<'a> {
    lang: &'a Language,
    samples: &'a Samples,
    cube: Vec<[u64; 3]>,
    cache: HashMap<usize, Vec<Value>>,
}

impl<'a> Validation<'a> {
    pub fn new(lang: &'a Language, samples: &'a Samples) -> Self {
        Self {
            lang,
            samples,
            cube: points(5),
            cache: HashMap::new(),
        }
    }
    pub fn check(&mut self, (a, b): Pair) -> Outcome {
        for id in [a, b] {
            self.cache.entry(id).or_insert_with(|| {
                self.cube
                    .iter()
                    .map(|p| {
                        if p.iter().all(|&x| x <= 2) {
                            self.samples.values[id][(p[0] * 9 + p[1] * 3 + p[2]) as usize]
                        } else {
                            self.lang.arena.eval_expr(self.lang.terms[id].expr, p, FUEL)
                        }
                    })
                    .collect()
            });
        }
        compare(&self.cube, &self.cache[&a], &self.cache[&b])
    }
}
