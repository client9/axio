//! Human reference functions. Only the hand-picked arm and the observer that
//! runs after an arm has finished may use this file.
use axio::{Arena, FuncId};

/// None marks inputs where conventions differ, such as division by zero.
type Rule = fn(u64, u64) -> Option<u64>;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Group {
    Basic,
    Comparison,
    Number,
    /// Stepping stones for the hand-picked arm. Never reported as landmarks.
    Helper,
}
use Group::*;

pub struct Reference {
    pub name: &'static str,
    pub group: Group,
    pub arity: usize,
    /// Zero and one may be exchanged, because a machine has no truth convention.
    pub truth: bool,
    pub rule: Rule,
}

const fn f(name: &'static str, group: Group, arity: usize, truth: bool, rule: Rule) -> Reference {
    Reference {
        name,
        group,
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

fn binomial(n: u64, k: u64) -> u64 {
    (0..k).fold(1, |c, i| if i < n { c * (n - i) / (i + 1) } else { 0 })
}

pub const PANEL: &[Reference] = &[
    f("predecessor", Basic, 1, false, |x, _| {
        Some(x.saturating_sub(1))
    }),
    f("zero_test", Basic, 1, true, |x, _| Some(u64::from(x == 0))),
    f("addition", Basic, 2, false, |x, y| Some(x + y)),
    f("doubling", Basic, 1, false, |x, _| Some(2 * x)),
    f("multiplication", Basic, 2, false, |x, y| Some(x * y)),
    f("square", Basic, 1, false, |x, _| Some(x * x)),
    f("cube", Basic, 1, false, |x, _| Some(x * x * x)),
    f("triangular", Basic, 1, false, |x, _| Some(x * (x + 1) / 2)),
    f("power_of_two", Basic, 1, false, |x, _| Some(1 << x)),
    f("factorial", Basic, 1, false, |x, _| Some((1..=x).product())),
    f("truncated_subtraction", Basic, 2, false, |x, y| {
        Some(x.saturating_sub(y))
    }),
    f("exponentiation", Basic, 2, false, |x, y| {
        Some(x.pow(y as u32))
    }),
    f("oddness", Basic, 1, true, |x, _| Some(x % 2)),
    f("minimum", Comparison, 2, false, |x, y| Some(x.min(y))),
    f("maximum", Comparison, 2, false, |x, y| Some(x.max(y))),
    f("absolute_difference", Comparison, 2, false, |x, y| {
        Some(x.abs_diff(y))
    }),
    f("equality", Comparison, 2, true, |x, y| {
        Some(u64::from(x == y))
    }),
    f("less_than", Comparison, 2, true, |x, y| {
        Some(u64::from(x < y))
    }),
    f("floor_of_half", Comparison, 1, false, |x, _| Some(x / 2)),
    f("quotient", Number, 2, false, |x, y| x.checked_div(y)),
    f("remainder", Number, 2, false, |x, y| x.checked_rem(y)),
    f("divisibility", Number, 2, true, |x, y| {
        x.checked_rem(y).map(|r| u64::from(r == 0))
    }),
    f("greatest_common_divisor", Number, 2, false, |x, y| {
        Some(gcd(x, y))
    }),
    f("primality", Number, 1, true, |x, _| {
        Some(u64::from(x > 1 && (2..x).all(|d| x % d != 0)))
    }),
    f("integer_square_root", Number, 1, false, |x, _| {
        (0..=x).rev().find(|r| r * r <= x)
    }),
    f("fibonacci", Number, 1, false, |x, _| {
        Some((0..x).fold((0, 1), |(a, b), _| (b, a + b)).0)
    }),
    f("binomial", Number, 2, false, |x, y| Some(binomial(x, y))),
    f("cantor_pairing", Number, 2, false, |x, y| {
        Some((x + y) * (x + y + 1) / 2 + y)
    }),
    // The next remainder after r when dividing by x: r + 1, or 0 at x.
    f("next_remainder", Helper, 2, false, |x, r| {
        Some(if r + 1 < x { r + 1 } else { 0 })
    }),
    // y when x is positive, otherwise zero.
    f("guard", Helper, 2, false, |x, y| {
        Some(if x > 0 { y } else { 0 })
    }),
    // x when x is below y, otherwise zero.
    f("keep_below", Helper, 2, false, |x, y| {
        Some(if x < y { x } else { 0 })
    }),
    f("triangular_plus", Helper, 2, false, |x, y| {
        Some(x * (x + 1) / 2 + y)
    }),
    f("divides_next", Helper, 2, true, |x, y| {
        (y + 1).checked_rem(x).map(|r| u64::from(r == 0))
    }),
];

impl Reference {
    pub fn is_landmark(&self) -> bool {
        matches!(self.group, Comparison | Number)
    }

    /// Truth values agree by accident on short ranges, so landmarks are
    /// checked further than fast-growing basic functions.
    pub fn check_max(&self, [basic, unary, binary]: [u64; 3]) -> u64 {
        match (self.group, self.arity) {
            (Basic, _) => basic,
            (_, 1) => unary,
            _ => binary,
        }
    }

    /// Expected outputs, for one argument order and one truth convention.
    fn matches(&self, outputs: &[u64], max: u64, swap: bool, flip: bool) -> bool {
        let last = if self.arity == 1 { 0 } else { max };
        let inputs = (0..=max).flat_map(|x| (0..=last).map(move |y| (x, y)));
        inputs.zip(outputs).all(|((x, y), &got)| {
            let want = if swap {
                (self.rule)(y, x)
            } else {
                (self.rule)(x, y)
            };
            want.is_none_or(|v| got == if flip { 1 - v } else { v })
        })
    }

    /// Any argument order, and either truth convention for a predicate.
    pub fn fits(&self, outputs: &[u64], arity: usize, max: u64) -> bool {
        arity == self.arity
            && [false, true].iter().any(|&swap| {
                (self.arity == 2 || !swap)
                    && [false, true].iter().any(|&flip| {
                        (self.truth || !flip) && self.matches(outputs, max, swap, flip)
                    })
            })
    }

    /// Check one definition on the larger grid.
    pub fn confirms(&self, a: &Arena, id: FuncId, max: u64, fuel: u64) -> bool {
        crate::search::outputs(a, id, max, fuel)
            .is_some_and(|v| self.fits(&v, a.definition(id).arity(), max))
    }
}
