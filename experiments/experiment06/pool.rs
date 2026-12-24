//! One frozen candidate pool per vocabulary. Screening values are computed
//! once per term. Every arm is still charged for each comparison it makes.
use super::{
    pattern::key,
    plan::Plan,
    syntax::{Definition, Equation, Head, Term},
    Result,
};
use axio::{Arena, EvalError, Expr, ExprId, FuncId};
use std::collections::{BTreeSet, HashMap};
use std::thread;

type Value = std::result::Result<u64, EvalError>;

pub fn build_arena(defs: &[Definition]) -> Result<Arena> {
    let mut arena = Arena::new(1_000_000);
    let mut ids = vec![];
    for (i, d) in defs.iter().enumerate() {
        let body = intern(&mut arena, &ids, &d.body)?;
        let arity = d.arity;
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
            return Err("duplicate definition".into());
        }
        ids.push(id);
    }
    Ok(arena)
}

fn intern(a: &mut Arena, ids: &[FuncId], t: &Term) -> Result<ExprId> {
    let args =
        t.1.iter()
            .map(|x| intern(a, ids, x))
            .collect::<Result<Vec<_>>>()?;
    Ok(a.intern(match t.0 {
        Head::Zero => Expr::Zero,
        Head::Var(i) => Expr::Var(i),
        Head::Succ => Expr::Succ(args[0]),
        Head::Call(i) => Expr::Call(ids[i], args.into()),
    })?)
}

/// Experiment 03 order: successors first, then calls by ID and size split.
pub fn terms(ops: &[usize], max: usize) -> Vec<Term> {
    let mut layers: Vec<Vec<Term>> = vec![vec![], vec![Term::zero()]];
    layers[1].extend((0..3).map(Term::var));
    for k in 2..=max {
        let mut out: Vec<_> = layers[k - 1]
            .iter()
            .map(|x| Term(Head::Succ, vec![x.clone()]))
            .collect();
        for &f in ops {
            for i in 1..k - 1 {
                for x in &layers[i] {
                    for y in &layers[k - 1 - i] {
                        out.push(Term(Head::Call(f), vec![x.clone(), y.clone()]));
                    }
                }
            }
        }
        layers.push(out);
    }
    layers.into_iter().flatten().collect()
}

pub struct Candidate {
    pub equation: Equation,
    pub size: usize,
    pub stratum: usize,
    sides: [usize; 2],
}

pub struct Pool {
    pub candidates: Vec<Candidate>,
    /// Total size and erased shape, in increasing order.
    pub strata: Vec<(usize, String)>,
    pub terms: usize,
    pub incomplete: usize,
    pub raw_pairs: usize,
    pub distinct: usize,
    pub unfolds: usize,
    values: Vec<Vec<Value>>,
    points: Vec<[u64; 3]>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Screen {
    Survived,
    Refuted([u64; 3], u64, u64),
    Unknown([u64; 3]),
}

/// Drop operation IDs and variable names, keeping constructors and arities.
pub fn shape(text: &str) -> String {
    let mut out = String::new();
    let mut named = false;
    for c in text.chars() {
        if !(named && c.is_ascii_digit()) {
            named = matches!(c, 'f' | '$');
            out.push(c);
        }
    }
    out
}

pub fn unfolds(eq: &Equation, defs: &[Definition]) -> bool {
    eq.0.unfold(defs).as_ref() == Some(&eq.1) || eq.1.unfold(defs).as_ref() == Some(&eq.0)
}

impl Pool {
    pub fn build(defs: &[Definition], plan: &Plan) -> Result<Self> {
        let ops: Vec<_> = (0..defs.len()).filter(|&i| defs[i].selected).collect();
        if ops.iter().any(|&i| defs[i].arity != 2) {
            return Err("expected binary operations".into());
        }
        let mut arena = build_arena(defs)?;
        let ids: Vec<_> = arena.ids().collect();
        let terms = terms(&ops, plan.term_size);
        let exprs = terms
            .iter()
            .map(|t| intern(&mut arena, &ids, t))
            .collect::<Result<Vec<_>>>()?;
        let n = plan.screen_max + 1;
        let points: Vec<_> = (0..n * n * n)
            .map(|i| [i / (n * n), i / n % n, i % n])
            .collect();
        let values: Vec<Vec<Value>> = exprs
            .iter()
            .map(|&e| {
                points
                    .iter()
                    .map(|p| arena.eval_expr(e, p, plan.fuel))
                    .collect()
            })
            .collect();
        let mut groups: HashMap<Vec<u64>, Vec<usize>> = HashMap::new();
        let mut incomplete = 0;
        for (i, row) in values.iter().enumerate() {
            let small: Option<Vec<_>> = points
                .iter()
                .zip(row)
                .filter(|(p, _)| p.iter().all(|&x| x <= plan.pool_max))
                .map(|(_, v)| v.ok())
                .collect();
            match small {
                Some(v) => groups.entry(v).or_default().push(i),
                None => incomplete += 1,
            }
        }
        let raw_pairs = groups.values().map(|g| g.len() * (g.len() - 1) / 2).sum();
        if raw_pairs > plan.pair_limit {
            return Err("raw pair limit exceeded".into());
        }
        let pairs: Vec<_> = groups
            .values()
            .flat_map(|g| {
                g.iter()
                    .enumerate()
                    .flat_map(|(n, &a)| g[n + 1..].iter().map(move |&b| (a, b)))
            })
            .collect();
        let keys: BTreeSet<String> = thread::scope(|s| {
            let jobs: Vec<_> = pairs
                .chunks(pairs.len() / 8 + 1)
                .map(|chunk| {
                    let terms = &terms;
                    s.spawn(move || {
                        chunk
                            .iter()
                            .map(|&(a, b)| key(&Equation(terms[a].clone(), terms[b].clone())))
                            .collect::<BTreeSet<_>>()
                    })
                })
                .collect();
            jobs.into_iter()
                .flat_map(|j| j.join().expect("key worker"))
                .collect()
        });
        let index: HashMap<_, _> = terms.iter().map(Term::to_string).zip(0..).collect();
        let distinct = keys.len();
        let mut unfolded = 0;
        let mut rows = vec![];
        for k in &keys {
            let (a, b) = k.split_once(" = ").ok_or("bad key")?;
            let sides = [index[a], index[b]];
            let equation = Equation(terms[sides[0]].clone(), terms[sides[1]].clone());
            if equation.0 == equation.1 {
                return Err("reflexive candidate".into());
            }
            if unfolds(&equation, defs) {
                unfolded += 1;
                continue;
            }
            let size = equation.0.size() + equation.1.size();
            rows.push((equation, size, sides, (size, shape(k))));
        }
        let strata: Vec<_> = rows
            .iter()
            .map(|r| r.3.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let candidates = rows
            .into_iter()
            .map(|(equation, size, sides, s)| Candidate {
                equation,
                size,
                sides,
                stratum: strata.binary_search(&s).expect("known stratum"),
            })
            .collect();
        Ok(Self {
            candidates,
            strata,
            terms: terms.len(),
            incomplete,
            raw_pairs,
            distinct,
            unfolds: unfolded,
            values,
            points,
        })
    }

    pub fn sizes(&self) -> Vec<usize> {
        self.candidates.iter().map(|c| c.size).collect()
    }

    /// Return the outcome and the number of function-side evaluations charged.
    /// A mismatch at a later point takes precedence over an earlier failure.
    pub fn screen(&self, id: usize) -> (Screen, usize) {
        let [a, b] = self.candidates[id].sides;
        compare(&self.points, &self.values[a], &self.values[b])
    }
}

fn compare(points: &[[u64; 3]], left: &[Value], right: &[Value]) -> (Screen, usize) {
    let mut unknown = None;
    for (i, ((&p, l), r)) in points.iter().zip(left).zip(right).enumerate() {
        match (l, r) {
            (Ok(x), Ok(y)) if x != y => return (Screen::Refuted(p, *x, *y), 2 * (i + 1)),
            (Ok(_), Ok(_)) => (),
            _ => {
                unknown.get_or_insert(p);
            }
        }
    }
    (
        unknown.map_or(Screen::Survived, Screen::Unknown),
        2 * points.len(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screening_charges_and_precedence() {
        let points = [[0, 0, 0], [0, 0, 1], [0, 0, 2]];
        let bad = Err(EvalError::FuelExhausted);
        let row = [Ok(1), bad, Ok(3)];
        assert_eq!(
            compare(&points, &row, &row),
            (Screen::Unknown(points[1]), 6)
        );
        assert_eq!(
            compare(&points, &row, &[Ok(1), Ok(2), Ok(4)]),
            (Screen::Refuted(points[2], 3, 4), 6)
        );
        assert_eq!(
            compare(&points, &row, &[Ok(2), bad, Ok(3)]),
            (Screen::Refuted(points[0], 1, 2), 2)
        );
    }

    #[test]
    fn shapes_keep_zero_and_drop_names() {
        assert_eq!(shape("$0 = (f12 (s $1) 0)"), "$ = (f (s $) 0)");
    }
}
