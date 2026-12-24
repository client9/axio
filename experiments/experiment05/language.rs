//! Translate the checked archive into Axio's evaluator, without regenerating
//! the vocabulary or consulting any previous observations.
use super::syntax::{Definition, Equation, Head, Term};
use super::Result;
use axio::{Arena, EvalError, Expr, ExprId, FuncId};
use std::collections::{BTreeMap, BTreeSet};

pub struct Language {
    arena: Arena,
    ids: Vec<FuncId>,
    pub selected: Vec<usize>,
    pub family: BTreeMap<usize, usize>,
    calls: Vec<BTreeSet<usize>>,
}

fn intern(a: &mut Arena, ids: &[FuncId], t: &Term) -> Result<ExprId> {
    let e = match t.0 {
        Head::Zero => Expr::Zero,
        Head::Var(i) => Expr::Var(i),
        Head::Succ => Expr::Succ(intern(a, ids, &t.1[0])?),
        Head::Call(i) => Expr::Call(
            ids[i],
            t.1.iter()
                .map(|arg| intern(a, ids, arg))
                .collect::<Result<_>>()?,
        ),
    };
    Ok(a.intern(e)?)
}

fn erase(t: &Term) -> Term {
    if t.0 == Head::Succ {
        return erase(&t.1[0]);
    }
    Term(t.0, t.1.iter().map(erase).collect())
}

pub fn calls(t: &Term, set: &mut BTreeSet<usize>) {
    if let Head::Call(i) = t.0 {
        set.insert(i);
    }
    for x in &t.1 {
        calls(x, set);
    }
}

impl Language {
    pub fn new(defs: &[Definition]) -> Result<Self> {
        let mut arena = Arena::new(1_000_000);
        let mut ids = vec![];
        let mut selected = vec![];
        let mut dependencies = Vec::<BTreeSet<usize>>::new();
        for (i, d) in defs.iter().enumerate() {
            let arity = d.arity;
            let body = intern(&mut arena, &ids, &d.body)?;
            let def = match &d.step {
                None => axio::Definition::Direct { arity, body },
                Some(step) => axio::Definition::Recursive {
                    arity,
                    base: body,
                    step: intern(&mut arena, &ids, step)?,
                },
            };
            let id = arena.define(def)?;
            if id.index() != i {
                return Err("unexpected definition alias".into());
            }
            ids.push(id);
            if d.selected {
                if arity != 2 {
                    return Err("v1 expects binary operations".into());
                }
                selected.push(i);
            }
            let mut direct = BTreeSet::new();
            calls(&d.body, &mut direct);
            if let Some(s) = &d.step {
                calls(s, &mut direct)
            }
            let mut closure = BTreeSet::from([i]);
            for id in direct {
                closure.extend(&dependencies[id]);
            }
            dependencies.push(closure);
        }
        // Merge structural siblings and any operations indistinguishable
        // through 3 under either input ordering. Agreement only blocks a split.
        let mut family: BTreeMap<_, _> = selected.iter().map(|&i| (i, i)).collect();
        let mut signatures = BTreeMap::new();
        for &i in &selected {
            let mut values = vec![];
            for flip in [false, true] {
                let mut grid = vec![];
                for x in 0..=3 {
                    for y in 0..=3 {
                        let args = if flip { [y, x] } else { [x, y] };
                        grid.push(
                            arena
                                .eval(ids[i], &args, 100_000)
                                .map_err(|_| "incomplete alias check")?,
                        );
                    }
                }
                values.push(grid);
            }
            values.sort();
            signatures.insert(i, values);
        }
        let skeleton = |i: usize| (erase(&defs[i].body), defs[i].step.as_ref().map(erase));
        for &i in &selected {
            for &j in &selected {
                if i < j && (skeleton(i) == skeleton(j) || signatures[&i] == signatures[&j]) {
                    let (a, b) = (family[&i], family[&j]);
                    for f in family.values_mut() {
                        if *f == a || *f == b {
                            *f = a.min(b);
                        }
                    }
                }
            }
        }
        Ok(Self {
            arena,
            ids,
            selected,
            family,
            calls: dependencies,
        })
    }

    pub fn closure(&self, id: usize) -> &BTreeSet<usize> {
        &self.calls[id]
    }

    pub fn vector(&mut self, t: &Term) -> Result<std::result::Result<Vec<u64>, EvalError>> {
        let id = intern(&mut self.arena, &self.ids, t)?;
        Ok((0..9)
            .map(|i| self.arena.eval_expr(id, &[i / 3, i % 3, 0], 100_000))
            .collect())
    }

    pub fn screen(&mut self, eq: &Equation) -> Result<Screen> {
        let a = intern(&mut self.arena, &self.ids, &eq.0)?;
        let b = intern(&mut self.arena, &self.ids, &eq.1)?;
        let mut failure = None;
        for i in 0..64 {
            let p = [i / 16, (i / 4) % 4, i % 4];
            match (
                self.arena.eval_expr(a, &p, 100_000),
                self.arena.eval_expr(b, &p, 100_000),
            ) {
                (Ok(x), Ok(y)) if x != y => {
                    return Ok(Screen::Refuted(format!("{p:?} {x} != {y}")))
                }
                (Ok(_), Ok(_)) => (),
                (x, y) => {
                    failure.get_or_insert_with(|| format!("{p:?} {x:?} {y:?}"));
                }
            }
        }
        Ok(failure.map_or(Screen::Survived, Screen::Unknown))
    }
}

pub enum Screen {
    Survived,
    Refuted(String),
    Unknown(String),
}
