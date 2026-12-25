//! Checks every generated definition against the reference list, including
//! those discarded as repeats. It records and never affects the search.
use crate::landmarks::{Group, Reference, PANEL};
use crate::old::standalone;
use crate::search::{Fail, Outputs, Tally, Watch};
use crate::values::FAIL;
use axio::{Arena, Definition};

/// Never used to judge an earlier experiment. Reported, not decisive.
pub const FRESH: &[Reference] = &[
    fresh("least_common_multiple", 2, false, |x, y| {
        Some(if x * y == 0 { 0 } else { x * y / gcd(x, y) })
    }),
    fresh("number_of_divisors", 1, false, |x, _| {
        Some((1..=x).filter(|d| x % d == 0).count() as u64)
    }),
    fresh("perfect_square_test", 1, true, |x, _| {
        Some(u64::from((0..=x).any(|r| r * r == x)))
    }),
    fresh("power_of_two_test", 1, true, |x, _| {
        Some(u64::from(x.is_power_of_two()))
    }),
    fresh("floor_of_third", 1, false, |x, _| Some(x / 3)),
    fresh("collatz_step", 1, false, |x, _| {
        Some(if x % 2 == 0 { x / 2 } else { 3 * x + 1 })
    }),
];

const fn fresh(
    name: &'static str,
    arity: usize,
    truth: bool,
    rule: fn(u64, u64) -> Option<u64>,
) -> Reference {
    Reference {
        name,
        group: Group::Number,
        arity,
        truth,
        rule,
    }
}

fn gcd(x: u64, y: u64) -> u64 {
    if y == 0 {
        x
    } else {
        gcd(y, x % y)
    }
}

pub fn everything() -> impl Iterator<Item = &'static Reference> {
    PANEL.iter().chain(FRESH)
}

/// Largest input checked: basic, one-input landmark, two-input landmark.
pub const CHECKS: [u64; 3] = [8, 30, 12];
pub const FUEL: u64 = 250_000_000;

pub struct Hit {
    pub cost: usize,
    pub text: String,
}

pub struct Observer {
    pub hits: Vec<Option<Hit>>,
    wide: u64,
}

impl Observer {
    pub fn new(wide: u64) -> Self {
        Self {
            hits: everything().map(|_| None).collect(),
            wide,
        }
    }
}

/// Quick test on outputs already known. Failures say nothing either way.
pub fn possible(p: &Reference, outputs: &[u64], wide: u64) -> bool {
    let max = wide.min(p.check_max(CHECKS));
    let last = if p.arity == 1 { 0 } else { wide };
    let fits = |swap: bool, flip: bool| {
        let inputs = (0..=wide).flat_map(|x| (0..=last).map(move |y| (x, y)));
        inputs.zip(outputs).all(|((x, y), &got)| {
            if x > max || y > max || got == FAIL {
                return true;
            }
            let want = if swap { (p.rule)(y, x) } else { (p.rule)(x, y) };
            want.is_none_or(|v| got == if flip { 1 - v } else { v })
        })
    };
    fits(false, false)
        || (p.truth && fits(false, true))
        || (p.arity == 2 && (fits(true, false) || (p.truth && fits(true, true))))
}

impl Watch for Observer {
    fn see(
        &mut self,
        a: &mut Arena,
        d: Definition,
        outputs: &Outputs,
        t: &Tally,
    ) -> Result<(), Fail> {
        for (slot, p) in self.hits.iter_mut().zip(everything()) {
            // Stepping stones for Experiment 07's hand-picked arm are not listed.
            if slot.is_some() || p.group == Group::Helper || p.arity != d.arity() {
                continue;
            }
            if possible(p, outputs, self.wide) {
                let id = a.define(d)?;
                if p.confirms(a, id, p.check_max(CHECKS), FUEL) {
                    *slot = Some(Hit {
                        cost: t.cost,
                        text: standalone(a, id)?,
                    });
                }
            }
        }
        Ok(())
    }
}
