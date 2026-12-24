//! Iterative deepening on pairs of terms. Successful paths are translated
//! into primitive checker instructions, with no trusted search shortcuts.
use super::syntax::{Definition, Equation, Head, Term, SIZE, WIDTH};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

pub const PER_GOAL: usize = 10_000;
pub const PER_ARM: usize = 1_000_000;
pub const DEPTH: usize = 6;

#[derive(Clone, Copy, PartialEq)]
pub enum Arm {
    Unfold,
    Induction,
    Reuse,
}

impl Arm {
    pub fn name(self) -> &'static str {
        match self {
            Self::Unfold => "unfold",
            Self::Induction => "induction",
            Self::Reuse => "reuse",
        }
    }
}

struct Pattern<'a> {
    id: usize,
    direction: &'static str,
    from: &'a Term,
    to: &'a Term,
}

fn matches<'a>(pattern: &Term, value: &'a Term, args: &mut [Option<&'a Term>; WIDTH]) -> bool {
    if let Head::Var(i) = pattern.0 {
        return *args[i].get_or_insert(value) == value;
    }
    pattern.0 == value.0
        && pattern
            .1
            .iter()
            .zip(&value.1)
            .all(|(p, v)| matches(p, v, args))
}

struct Rules<'a> {
    defs: &'a [Definition],
    index: HashMap<Head, Vec<Pattern<'a>>>,
}

impl<'a> Rules<'a> {
    fn new(defs: &'a [Definition], lemmas: &'a [Equation]) -> Self {
        let mut index = HashMap::<_, Vec<_>>::new();
        for (id, Equation(a, b)) in lemmas.iter().enumerate() {
            for (from, to, direction) in [(a, b, "lr"), (b, a, "rl")] {
                if !matches!(from.0, Head::Call(_) | Head::Succ)
                    || from.size() < to.size()
                    || (0..WIDTH).any(|i| to.uses(i) && !from.uses(i))
                {
                    continue;
                }
                index.entry(from.0).or_default().push(Pattern {
                    id,
                    direction,
                    from,
                    to,
                });
            }
        }
        Self { defs, index }
    }
}

#[derive(Clone)]
struct Rewrite {
    result: Term,
    rule: String,
    parents: Vec<(usize, Term)>,
}

struct PathSearch<'a> {
    rules: &'a Rules<'a>,
    ih: Option<&'a Equation>,
    moves: HashMap<Term, Rc<Vec<Rewrite>>>,
    seen: HashMap<Equation, usize>,
    remaining: &'a mut usize,
}

impl PathSearch<'_> {
    fn rewrites(&mut self, term: &Term) -> Rc<Vec<Rewrite>> {
        if let Some(known) = self.moves.get(term) {
            return known.clone();
        }
        let mut out = vec![];
        let mut seen = HashSet::from([term.clone()]);
        let mut emit = |result: Term, rule: String| {
            if result.size() <= SIZE && seen.insert(result.clone()) {
                out.push(Rewrite {
                    result,
                    rule,
                    parents: vec![],
                });
            }
        };
        if let Some(rhs) = term.unfold(self.rules.defs) {
            emit(rhs, format!("unfold\t{term}"));
        }
        if let Some(Equation(a, b)) = self.ih {
            if term == a {
                emit(b.clone(), "ih".into());
            }
            if term == b {
                emit(a.clone(), "reverse_ih".into());
            }
        }
        if let Some(patterns) = self.rules.index.get(&term.0) {
            for p in patterns {
                let mut bindings = [None; WIDTH];
                if matches(p.from, term, &mut bindings) {
                    let args = bindings.map(|x| x.cloned().unwrap_or_else(Term::zero));
                    let result = p.to.apply(&args);
                    if result.size() <= term.size() {
                        emit(
                            result,
                            format!(
                                "lemma\t{}\t{}\t{}\t{}\t{}",
                                p.id, p.direction, args[0], args[1], args[2]
                            ),
                        );
                    }
                }
            }
        }
        for (i, child) in term.1.iter().enumerate() {
            for sub in self.rewrites(child).iter() {
                let mut result = term.clone();
                result.1[i] = sub.result.clone();
                if result.size() <= SIZE && seen.insert(result.clone()) {
                    let mut parents = sub.parents.clone();
                    parents.push((i, term.clone()));
                    out.push(Rewrite {
                        result,
                        rule: sub.rule.clone(),
                        parents,
                    });
                }
            }
        }
        let moves = Rc::new(out);
        self.moves.insert(term.clone(), moves.clone());
        moves
    }

    // Emit in postorder. A left rewrite A -> C composes with C = B.
    // For a right rewrite B -> C, compose A = C with its inverse.
    fn visit(
        &mut self,
        eq: &Equation,
        depth: usize,
        proof: &mut Proof,
        scope: &str,
    ) -> Option<usize> {
        if eq.0 == eq.1 {
            return Some(proof.add(scope, format!("refl\t{}", eq.0)));
        }
        if depth == 0 || *self.remaining == 0 || self.seen.get(eq).is_some_and(|&d| d >= depth) {
            return None;
        }
        self.seen.insert(eq.clone(), depth);
        *self.remaining -= 1;
        for (left, side) in [(true, &eq.0), (false, &eq.1)] {
            for change in self.rewrites(side).iter() {
                let next = if left {
                    Equation(change.result.clone(), eq.1.clone())
                } else {
                    Equation(eq.0.clone(), change.result.clone())
                };
                if let Some(tail) = self.visit(&next, depth - 1, proof, scope) {
                    let mut step = if change.rule == "reverse_ih" {
                        let i = proof.add(scope, "ih".into());
                        proof.add(scope, format!("sym\t{i}"))
                    } else {
                        proof.add(scope, change.rule.clone())
                    };
                    for (i, parent) in &change.parents {
                        step = proof.add(scope, format!("cong\t{step}\t{i}\t{parent}"));
                    }
                    let pair = if left {
                        (step, tail)
                    } else {
                        (tail, proof.add(scope, format!("sym\t{step}")))
                    };
                    return Some(proof.add(scope, format!("trans\t{}\t{}", pair.0, pair.1)));
                }
            }
        }
        None
    }
}

#[derive(Default)]
pub struct Proof {
    pub induction: Option<usize>,
    pub body: String,
    nodes: usize,
}

impl Proof {
    fn add(&mut self, scope: &str, rule: String) -> usize {
        self.body.push_str(&format!("{scope}\t{rule}\n"));
        self.nodes += 1;
        self.nodes - 1
    }
}

pub fn search(
    defs: &[Definition],
    goal: &Equation,
    arm: Arm,
    proved: &[Equation],
    remaining: &mut usize,
) -> Option<Proof> {
    let rules = Rules::new(defs, if arm == Arm::Reuse { proved } else { &[] });
    let mut solve = |eq: &Equation, ih: Option<&Equation>, proof: &mut Proof, scope: &str| {
        let mut path = PathSearch {
            rules: &rules,
            ih,
            moves: HashMap::new(),
            seen: HashMap::new(),
            remaining,
        };
        for depth in 1..=DEPTH {
            path.seen.clear();
            if let Some(node) = path.visit(eq, depth, proof, scope) {
                return Some(node);
            }
        }
        None
    };
    let mut proof = Proof::default();
    if solve(goal, None, &mut proof, "root").is_some() {
        return Some(proof);
    }
    if arm == Arm::Unfold {
        return None;
    }
    for i in 0..WIDTH {
        if !goal.0.uses(i) && !goal.1.uses(i) {
            continue;
        }
        let mut proof = Proof {
            induction: Some(i),
            ..Proof::default()
        };
        let base = goal.case(i, Term::zero());
        let Some(b) = solve(&base, None, &mut proof, "base") else {
            continue;
        };
        let ih = goal.case(i, Term::var(WIDTH));
        let step = goal.case(i, Term(Head::Succ, vec![Term::var(WIDTH)]));
        if let Some(s) = solve(&step, Some(&ih), &mut proof, "step") {
            proof.add("root", format!("induct\t{b}\t{s}"));
            return Some(proof);
        }
    }
    None
}
