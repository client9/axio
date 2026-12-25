//! Count separate proved equations about one function. The prover may use
//! theorems about functions kept earlier. Proofs count only once checked.
use crate::checker::Book;
use crate::climb::Settings;
use crate::prover::{self, Arm};
use crate::syntax::{Definition, Equation, Head, Term};
use axio::{Arena, Expr, ExprId, FuncId};
use std::collections::{BTreeMap, HashMap};

type Result<T> = std::result::Result<T, crate::search::Fail>;

#[derive(Clone)]
pub struct Theorem {
    pub equation: Equation,
    pub induction: Option<usize>,
    pub body: String,
}

pub struct Laws {
    /// Checked equations that are not instances of one another.
    pub separate: usize,
    pub goals: usize,
    /// Proof attempts, counting repeats.
    pub tried: usize,
    pub expansions: usize,
    pub checked: Vec<Theorem>,
}

fn term(a: &Arena, e: ExprId) -> Term {
    match a.expr(e) {
        Expr::Zero => Term::zero(),
        Expr::Var(j) => Term::var(*j),
        Expr::Succ(x) => Term(Head::Succ, vec![term(a, *x)]),
        Expr::Call(f, args) => {
            let args = args.iter().map(|&x| term(a, x)).collect();
            Term(Head::Call(f.index()), args)
        }
    }
}

pub fn definitions(a: &Arena) -> Vec<Definition> {
    let one = |f| {
        let (arity, body, step) = match a.definition(f) {
            axio::Definition::Direct { arity, body } => (arity, body, None),
            axio::Definition::Recursive { arity, base, step } => (arity, base, Some(step)),
        };
        Definition {
            arity,
            body: term(a, body),
            step: step.map(|s| term(a, s)),
            selected: true,
        }
    };
    a.ids().map(one).collect()
}

/// Terms of up to `size` nodes over zero, successor, three variables and f.
fn terms(a: &mut Arena, f: FuncId, size: usize) -> Result<Vec<ExprId>> {
    let mut layers = vec![vec![], vec![a.intern(Expr::Zero)?]];
    for j in 0..3 {
        layers[1].push(a.intern(Expr::Var(j))?);
    }
    for k in 2..=size {
        let mut out = Vec::new();
        for &x in &layers[k - 1] {
            out.push(a.intern(Expr::Succ(x))?);
        }
        if a.definition(f).arity() == 1 {
            for &x in &layers[k - 1] {
                out.push(a.intern(Expr::Call(f, [x].into()))?);
            }
        } else {
            for i in 1..k - 1 {
                for &x in &layers[i] {
                    for &y in &layers[k - 1 - i] {
                        out.push(a.intern(Expr::Call(f, [x, y].into()))?);
                    }
                }
            }
        }
        layers.push(out);
    }
    Ok(layers.concat())
}

/// One spelling for equations that differ by names or by swapping sides.
fn normal(l: &Term, r: &Term) -> Equation {
    fn rename(t: &mut Term, names: &mut Vec<usize>) {
        if let Head::Var(i) = &mut t.0 {
            let n = names.iter().position(|x| x == i).unwrap_or_else(|| {
                names.push(*i);
                names.len() - 1
            });
            *i = n;
        }
        t.1.iter_mut().for_each(|x| rename(x, names));
    }
    let spell = |a: &Term, b: &Term| {
        let (mut a, mut b, mut names) = (a.clone(), b.clone(), vec![]);
        rename(&mut a, &mut names);
        rename(&mut b, &mut names);
        (format!("{a} = {b}"), Equation(a, b))
    };
    let (x, y) = (spell(l, r), spell(r, l));
    if x.0 <= y.0 {
        x.1
    } else {
        y.1
    }
}

fn bind<'a>(pattern: &Term, value: &'a Term, to: &mut [Option<&'a Term>; 3]) -> bool {
    if let Head::Var(i) = pattern.0 {
        return *to[i].get_or_insert(value) == value;
    }
    let mut parts = pattern.1.iter().zip(&value.1);
    pattern.0 == value.0 && parts.all(|(p, v)| bind(p, v, to))
}

/// Whether b follows from a by substitution, in either orientation.
fn instance(a: &Equation, b: &Equation) -> bool {
    [(&b.0, &b.1), (&b.1, &b.0)].iter().any(|(l, r)| {
        let mut to = [None; 3];
        bind(&a.0, l, &mut to) && bind(&a.1, r, &mut to)
    })
}

pub fn separate(all: &[Theorem]) -> usize {
    let covered = |i: usize| {
        let one = &all[i].equation;
        all.iter()
            .enumerate()
            .any(|(j, t)| i != j && instance(&t.equation, one))
    };
    (0..all.len()).filter(|&i| !covered(i)).count()
}

/// Equations that hold on the grid, by size and then spelling.
fn goals(a: &mut Arena, f: FuncId, defs: &[Definition], s: &Settings) -> Result<Vec<Equation>> {
    let all = terms(a, f, s.law_term_size)?;
    let n = s.law_grid;
    let points: Vec<[u64; 3]> = (0..=n)
        .flat_map(|x| (0..=n).flat_map(move |y| (0..=n).map(move |z| [x, y, z])))
        .collect();
    let mut groups: HashMap<Vec<u64>, Vec<Term>> = HashMap::new();
    for e in all {
        let row: std::result::Result<Vec<_>, _> = points
            .iter()
            .map(|p| a.eval_expr(e, p, s.law_fuel))
            .collect();
        if let Ok(row) = row {
            groups.entry(row).or_default().push(term(a, e));
        }
    }
    let mut out = BTreeMap::new();
    for g in groups.values() {
        for (i, l) in g.iter().enumerate() {
            for r in &g[i + 1..] {
                let unfolds =
                    l.unfold(defs).as_ref() == Some(r) || r.unfold(defs).as_ref() == Some(l);
                if !unfolds {
                    let eq = normal(l, r);
                    let key = (l.size() + r.size(), format!("{} = {}", eq.0, eq.1));
                    out.insert(key, eq);
                }
            }
        }
    }
    Ok(out.into_values().collect())
}

/// Load earlier theorems by checking them again.
fn load<'a>(defs: &'a [Definition], known: &[Theorem]) -> Result<Book<'a>> {
    let mut book = Book::new(defs);
    for t in known {
        book.check(&t.equation, t.induction, &t.body)?;
    }
    Ok(book)
}

pub fn laws(a: &mut Arena, f: FuncId, known: &[Theorem], s: &Settings) -> Result<Laws> {
    let defs = definitions(a);
    let goals = goals(a, f, &defs, s)?;
    let mut book = load(&defs, known)?;
    let mut left = s.law_expansions;
    let mut checked = Vec::new();
    let mut tried = 0;
    let mut open: Vec<&Equation> = goals.iter().collect();
    // A needed lemma can be larger than the goal, so try open goals again
    // while the last pass proved something.
    loop {
        let before = checked.len();
        let mut failed = Vec::new();
        for goal in open {
            if left == 0 {
                break;
            }
            tried += 1;
            let limit = left.min(s.law_goal_expansions);
            let mut remaining = limit;
            let proof = prover::search(&defs, goal, Arm::Reuse, book.theorems(), &mut remaining);
            left -= limit - remaining;
            if let Some(p) = proof {
                book.check(goal, p.induction, &p.body)?;
                checked.push(Theorem {
                    equation: goal.clone(),
                    induction: p.induction,
                    body: p.body,
                });
            } else {
                failed.push(goal);
            }
        }
        if left == 0 || failed.is_empty() || checked.len() == before {
            break;
        }
        open = failed;
    }
    Ok(Laws {
        separate: separate(&checked),
        goals: goals.len(),
        tried,
        expansions: s.law_expansions - left,
        checked,
    })
}

/// Vocabulary, theorems and certificates for an independent check.
pub fn archive(a: &Arena, all: &[Theorem]) -> [(&'static str, String); 3] {
    let mut words = String::from("function\tselected\tdefinition\n");
    for f in a.ids() {
        words += &format!("{}\ttrue\t{}\n", f.index(), a.render(f));
    }
    let mut table = String::from("theorem\tinduction\tlhs\trhs\n");
    let mut proofs = String::new();
    for (i, t) in all.iter().enumerate() {
        let on = t.induction.map_or("-".into(), |v| v.to_string());
        table += &format!("{i}\t{on}\t{}\t{}\n", t.equation.0, t.equation.1);
        proofs += &format!("{}\n", t.body);
    }
    [
        ("vocabulary.tsv", words),
        ("theorems.tsv", table),
        ("certificates.txt", proofs),
    ]
}

/// Check a saved archive from its text alone. Returns the theorem count.
pub fn replay(words: &str, table: &str, proofs: &str) -> Result<usize> {
    let defs = crate::syntax::definitions(words)?;
    let mut book = Book::new(&defs);
    let bodies: Vec<_> = proofs.split_terminator("\n\n").collect();
    let rows: Vec<_> = table.lines().skip(1).collect();
    if bodies.len() != rows.len() {
        return Err("theorem and certificate counts differ".into());
    }
    for (row, body) in rows.iter().zip(bodies) {
        let [_, on, l, r] = row.split('\t').collect::<Vec<_>>()[..] else {
            return Err("bad theorem row".into());
        };
        let side = |t: &str| crate::syntax::parse(t, &defs, crate::syntax::WIDTH);
        let on = if on == "-" { None } else { Some(on.parse()?) };
        book.check(&Equation(side(l)?, side(r)?), on, body)?;
    }
    Ok(rows.len())
}
