//! Checks every generated definition against the reference list, including
//! those discarded as repeats. It records and never affects the search.
use crate::landmarks::{Reference, PANEL};
use crate::old::standalone;
use crate::search::{Fail, Outputs, Tally, Watch};
use crate::values::FAIL;
use axio::{Arena, Definition};

/// Largest input checked: basic, one-input landmark, two-input landmark.
pub const CHECKS: [u64; 3] = [8, 30, 12];
pub const FUEL: u64 = 250_000_000;

pub struct Hit {
    pub effort: usize,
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
            hits: PANEL.iter().map(|_| None).collect(),
            wide,
        }
    }

    pub fn landmarks(&self, effort: usize) -> usize {
        self.count(effort, true)
    }

    pub fn basics(&self, effort: usize) -> usize {
        self.count(effort, false)
    }

    fn count(&self, effort: usize, landmark: bool) -> usize {
        let hits = self.hits.iter().zip(PANEL);
        hits.filter(|(h, p)| {
            p.is_landmark() == landmark && h.as_ref().is_some_and(|h| h.effort <= effort)
        })
        .count()
    }
}

/// Quick test on outputs already known. Failures say nothing either way.
fn possible(p: &Reference, outputs: &[u64], wide: u64) -> bool {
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
        for (slot, p) in self.hits.iter_mut().zip(PANEL) {
            // Stepping stones for Experiment 07's hand-picked arm are not listed.
            if slot.is_some() || p.group == crate::landmarks::Group::Helper || p.arity != d.arity()
            {
                continue;
            }
            if possible(p, outputs, self.wide) {
                let id = a.define(d)?;
                if p.confirms(a, id, p.check_max(CHECKS), FUEL) {
                    *slot = Some(Hit {
                        effort: t.effort,
                        cost: a.cost(id),
                        text: standalone(a, id)?,
                    });
                }
            }
        }
        Ok(())
    }
}
