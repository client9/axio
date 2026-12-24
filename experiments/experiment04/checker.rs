//! The only way into the theorem store is successful replay. Node and theorem
//! references are zero-based offsets into strictly earlier rows.
use super::syntax::{parse, Definition, Equation, Head, Term, WIDTH};
use super::Result;
use std::collections::BTreeSet;
use std::fmt::Write;

pub struct Book<'a> {
    defs: &'a [Definition],
    proved: Vec<Equation>,
}

pub struct Checked {
    pub nodes: usize,
    pub dependencies: BTreeSet<usize>,
    pub trace: String,
}

impl<'a> Book<'a> {
    pub fn new(defs: &'a [Definition]) -> Self {
        Self {
            defs,
            proved: vec![],
        }
    }

    pub fn theorems(&self) -> &[Equation] {
        &self.proved
    }

    // Goals come from the validated queue, never from a searcher's assertion.
    pub fn check(
        &mut self,
        goal: &Equation,
        induction: Option<usize>,
        proof: &str,
    ) -> Result<Checked> {
        if induction.is_some_and(|i| i >= WIDTH) {
            return Err("induction variable out of scope".into());
        }
        let mut dependencies = BTreeSet::new();
        let mut nodes: Vec<(&str, Equation)> = Vec::new();
        let mut used = vec![];
        let mut trace = String::new();
        for line in proof.lines() {
            let fields: Vec<_> = line.split('\t').collect();
            let [scope, rule, args @ ..] = fields.as_slice() else {
                return Err("missing rule".into());
            };
            let width = match (*scope, induction) {
                ("root", None) | ("base", Some(_)) => WIDTH,
                ("step", Some(_)) => WIDTH + 1,
                ("root", Some(_)) if *rule == "induct" => WIDTH,
                _ => return Err("invalid proof context".into()),
            };
            let term = |s: &str| parse(s, self.defs, width);
            let subst = |xs: &[&str]| -> Result<Vec<Term>> {
                if xs.len() != WIDTH {
                    return Err("incomplete substitution".into());
                }
                xs.iter().map(|x| term(x)).collect()
            };
            let mut prior = |id: &str, context: &str| -> Result<&Equation> {
                let i = id.parse::<usize>()?;
                let (actual, eq) = nodes.get(i).ok_or("missing or forward reference")?;
                if *actual != context {
                    return Err("reference across contexts".into());
                }
                used[i] = true;
                Ok(eq)
            };
            let eq = match (*rule, args) {
                ("refl", [x]) => {
                    let x = term(x)?;
                    Equation(x.clone(), x)
                }
                ("sym", [a]) => {
                    let x = prior(a, scope)?;
                    Equation(x.1.clone(), x.0.clone())
                }
                ("trans", [a, b]) => {
                    let x = prior(a, scope)?;
                    let y = prior(b, scope)?;
                    if x.1 != y.0 {
                        return Err("transitivity mismatch".into());
                    }
                    Equation(x.0.clone(), y.1.clone())
                }
                ("cong", [a, pos, parent]) => {
                    let x = prior(a, scope)?;
                    let left = term(parent)?;
                    let mut right = left.clone();
                    let child = right
                        .1
                        .get_mut(pos.parse::<usize>()?)
                        .ok_or("bad child position")?;
                    if *child != x.0 {
                        return Err("congruence mismatch".into());
                    }
                    *child = x.1.clone();
                    Equation(left, right)
                }
                // No generalization of any result under a hypothesis, even
                // through an indirect reference. Lemmas remain universal.
                ("subst", [a, xs @ ..]) if *scope != "step" => prior(a, scope)?.apply(&subst(xs)?),
                ("unfold", [x]) => {
                    let left = term(x)?;
                    let right = left
                        .unfold(self.defs)
                        .ok_or("no defining equation applies")?;
                    Equation(left, right)
                }
                ("lemma", [id, direction, xs @ ..]) => {
                    let i = id.parse::<usize>()?;
                    let eq = self
                        .proved
                        .get(i)
                        .ok_or("unproved lemma")?
                        .apply(&subst(xs)?);
                    dependencies.insert(i);
                    match *direction {
                        "lr" => eq,
                        "rl" => Equation(eq.1, eq.0),
                        _ => return Err("invalid orientation".into()),
                    }
                }
                ("ih", []) if *scope == "step" => goal.case(induction.unwrap(), Term::var(WIDTH)),
                ("induct", [a, b]) if *scope == "root" => {
                    let i = induction.ok_or("no induction context")?;
                    let successor = Term(Head::Succ, vec![Term::var(WIDTH)]);
                    if prior(a, "base")? != &goal.case(i, Term::zero())
                        || prior(b, "step")? != &goal.case(i, successor)
                    {
                        return Err("wrong induction cases".into());
                    }
                    goal.clone()
                }
                _ => return Err(format!("invalid instruction {line:?}").into()),
            };
            if !eq.bounded() {
                return Err("intermediate term too large".into());
            }
            writeln!(
                trace,
                "{}\t{scope}\t{rule}\t{}\t{}",
                nodes.len(),
                eq.0,
                eq.1
            )?;
            nodes.push((scope, eq));
            used.push(false);
        }
        if !matches!(nodes.last(), Some(("root", eq)) if eq == goal) {
            return Err("missing or incorrect conclusion".into());
        }
        used.pop();
        if used.contains(&false) {
            return Err("unreachable proof node".into());
        }
        self.proved.push(goal.clone());
        Ok(Checked {
            nodes: nodes.len(),
            dependencies,
            trace,
        })
    }
}

#[cfg(test)]
#[path = "checker/tests.rs"]
mod tests;
