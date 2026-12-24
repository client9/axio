//! Only call heads may disagree. A shape retains arities, constructors and
//! the equality partition of all variable occurrences across both sides.
use super::{
    archive::Store,
    language::Language,
    syntax::{Equation, Head, Term},
    Output, Result,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

fn walk(t: &mut Term, f: &mut impl FnMut(&mut Head)) {
    f(&mut t.0);
    for c in &mut t.1 {
        walk(c, f);
    }
}

fn visit(eq: &mut Equation, mut f: impl FnMut(&mut Head)) {
    walk(&mut eq.0, &mut f);
    walk(&mut eq.1, &mut f);
}

fn number<T: PartialEq>(xs: &mut Vec<T>, x: T) -> usize {
    xs.iter().position(|v| *v == x).unwrap_or_else(|| {
        xs.push(x);
        xs.len() - 1
    })
}

#[derive(Clone)]
struct Alignment {
    id: usize,
    flip: bool,
    names: Vec<usize>,
    calls: Vec<usize>,
    shape: Equation,
}

impl Alignment {
    fn new(id: usize, eq: &Equation, flip: bool) -> Self {
        let mut shape = eq.clone();
        if flip {
            std::mem::swap(&mut shape.0, &mut shape.1);
        }
        let mut names = vec![];
        let mut calls = vec![];
        visit(&mut shape, |head| match head {
            Head::Var(i) => *i = number(&mut names, *i),
            Head::Call(i) => {
                calls.push(*i);
                *i = 0;
            }
            _ => (),
        });
        Self {
            id,
            flip,
            names,
            calls,
            shape,
        }
    }

    fn restore(&self, mut eq: Equation) -> Equation {
        visit(&mut eq, |h| {
            if let Head::Var(i) = h {
                *i = self.names[*i]
            }
        });
        if self.flip {
            Equation(eq.1, eq.0)
        } else {
            eq
        }
    }
}

pub fn key(eq: &Equation) -> String {
    [false, true]
        .into_iter()
        .map(|flip| {
            let a = Alignment::new(0, eq, flip);
            let mut shape = a.shape;
            let mut ids = a.calls.into_iter();
            visit(&mut shape, |h| {
                if let Head::Call(i) = h {
                    *i = ids.next().unwrap()
                }
            });
            format!("{} = {}", shape.0, shape.1)
        })
        .min()
        .unwrap()
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Slot {
    Fixed(usize),
    Hole(usize),
}

#[derive(Clone)]
pub struct Pattern {
    shape: Equation,
    slots: Vec<Slot>,
    pub holes: usize,
}

impl Pattern {
    pub fn fill(&self, args: &[usize]) -> Equation {
        let mut eq = self.shape.clone();
        let mut slots = self.slots.iter();
        visit(&mut eq, |h| {
            if let Head::Call(i) = h {
                *i = match *slots.next().unwrap() {
                    Slot::Fixed(f) => f,
                    Slot::Hole(k) => args[k],
                };
            }
        });
        eq
    }

    pub fn variables(&self) -> Vec<usize> {
        let mut vars = vec![];
        visit(&mut self.shape.clone(), |h| {
            if let Head::Var(i) = h {
                vars.push(*i)
            }
        });
        vars
    }

    pub fn reassign(&self, vars: &[usize]) -> Self {
        let mut p = self.clone();
        let mut it = vars.iter();
        visit(&mut p.shape, |h| {
            if let Head::Var(i) = h {
                *i = *it.next().unwrap()
            }
        });
        p
    }

    // Canonical names are local to the oriented whole equation. Reorder
    // slots together with their trees, then renumber holes on first use.
    fn oriented(&self, flip: bool) -> String {
        let a = Alignment::new(0, &self.shape, flip);
        let mut slots = self.slots.clone();
        if flip {
            let mut n = 0;
            walk(&mut self.shape.0.clone(), &mut |h| {
                if matches!(h, Head::Call(_)) {
                    n += 1;
                }
            });
            slots.rotate_left(n);
        }
        let skeleton = format!("{} = {}", a.shape.0, a.shape.1);
        let mut parts = skeleton.split("(f0 ");
        let mut text = String::from(parts.next().unwrap());
        let mut ids = vec![];
        for (slot, tail) in slots.iter().zip(parts) {
            match *slot {
                Slot::Fixed(i) => write!(text, "(f{i} ").unwrap(),
                Slot::Hole(i) => write!(text, "(?{} ", number(&mut ids, i)).unwrap(),
            }
            text.push_str(tail);
        }
        text
    }

    pub fn canonical(&self) -> String {
        self.oriented(false).min(self.oriented(true))
    }
}

fn generalize(a: &Alignment, b: &Alignment) -> Option<(Pattern, Vec<(usize, usize)>)> {
    if a.shape != b.shape {
        return None;
    }
    let mut pairs = vec![];
    let slots = a
        .calls
        .iter()
        .zip(&b.calls)
        .map(|(&x, &y)| {
            if x == y {
                Slot::Fixed(x)
            } else {
                Slot::Hole(number(&mut pairs, (x, y)))
            }
        })
        .collect();
    Some((
        Pattern {
            shape: a.shape.clone(),
            slots,
            holes: pairs.len(),
        },
        pairs,
    ))
}

pub struct Library {
    pub training: usize,
    pub patterns: BTreeMap<String, Pattern>,
}

pub fn extract(
    dir: &Output,
    store: &Store,
    lang: &Language,
    held: Option<usize>,
) -> Result<Library> {
    let equations = store.book.theorems();
    let mut groups: BTreeMap<String, Vec<Alignment>> = BTreeMap::new();
    let mut training = 0usize;
    let mut align = String::from("theorem\tflip\tvariables\toperations\tshape\n");
    let mut rejected = String::from("left\tflip_left\tright\tflip_right\treason\n");
    let mut support = String::from(
        "template\tleft\tflip_left\tright\tflip_right\tbindings_left_right\tcross_family\n",
    );
    for (id, t) in store.entries.iter().enumerate() {
        if !t.trainable(lang, held) {
            continue;
        }
        training += 1;
        for flip in [false, true] {
            let a = Alignment::new(id, &equations[id], flip);
            let k = format!("{} = {}", a.shape.0, a.shape.1);
            writeln!(align, "{id}\t{flip}\t{:?}\t{:?}\t{k}", a.names, a.calls)?;
            groups.entry(k).or_default().push(a);
        }
    }
    let mut found = BTreeMap::<String, (Pattern, BTreeSet<usize>, usize)>::new();
    let mut compared = 0;
    for group in groups.values() {
        for (i, a) in group.iter().enumerate() {
            for b in &group[i + 1..] {
                if a.id == b.id {
                    continue;
                }
                compared += 1;
                let pair = format!("{}\t{}\t{}\t{}", a.id, a.flip, b.id, b.flip);
                let (p, bindings) = generalize(a, b).ok_or("shape mismatch")?;
                if bindings.is_empty() {
                    writeln!(rejected, "{pair}\tno_disagreement")?;
                    continue;
                }
                let left = p.fill(&bindings.iter().map(|v| v.0).collect::<Vec<_>>());
                let right = p.fill(&bindings.iter().map(|v| v.1).collect::<Vec<_>>());
                if a.restore(left) != equations[a.id] || b.restore(right) != equations[b.id] {
                    return Err("failed support reconstruction".into());
                }
                let name = p.oriented(false);
                if name > p.oriented(true) {
                    writeln!(rejected, "{pair}\tmirror")?;
                    continue;
                }
                let distinct = bindings
                    .iter()
                    .all(|(x, y)| lang.family[x] != lang.family[y]);
                let row = found.entry(name.clone()).or_insert((p, BTreeSet::new(), 0));
                row.1.extend([a.id, b.id]);
                row.2 += usize::from(distinct);
                writeln!(support, "{name}\t{pair}\t{bindings:?}\t{distinct}")?;
                if !distinct {
                    writeln!(rejected, "{pair}\tshared_family")?;
                }
            }
        }
    }
    let mut patterns = BTreeMap::new();
    let mut templates =
        String::from("template\tholes\tsources\tcross_family_alignments\teligible\n");
    for (name, (p, sources, n)) in found {
        writeln!(
            templates,
            "{name}\t{}\t{sources:?}\t{n}\t{}",
            p.holes,
            n > 0
        )?;
        if n > 0 {
            patterns.insert(name, p);
        }
    }
    let pairs = training * training.saturating_sub(1) * 2;
    dir.write("alignments.tsv", &align)?;
    dir.write("support.tsv", &support)?;
    dir.write("rejected.tsv", &rejected)?;
    dir.write("templates.tsv", &templates)?;
    dir.write(
        "pairs.tsv",
        &format!(
            "orientations\tincompatible\tcompatible\n{pairs}\t{}\t{compared}\n",
            pairs - compared
        ),
    )?;
    Ok(Library { training, patterns })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(i: usize, args: Vec<Term>) -> Term {
        Term(Head::Call(i), args)
    }

    #[test]
    fn repeated_slots_and_relative_alignment() {
        let x = Term::var(0);
        let y = Term::var(1);
        let z = Term::var(2);
        let pair = |i, a: Term, b: Term| {
            Equation(call(i, vec![a.clone(), b.clone()]), call(i, vec![b, a]))
        };
        let a = pair(2, x.clone(), y.clone());
        let b = pair(3, z, y.clone());
        let left = Alignment::new(1, &a, false);
        let right = Alignment::new(2, &b, true);
        let (p, s) = generalize(&left, &right).unwrap();
        assert_eq!(s, vec![(2, 3)]);
        assert_eq!(p.holes, 1);
        assert_eq!(left.restore(p.fill(&[2])), a);
        assert_eq!(right.restore(p.fill(&[3])), b);
        assert_eq!(key(&a), key(&pair(2, y, x)));
        assert_eq!(p.canonical(), p.oriented(true));
    }

    #[test]
    fn retain_equal_heads_and_ordered_disagreements() {
        let v = Term::var(0);
        let f = |i| call(i, vec![v.clone(), Term::zero()]);
        let eq = |i, j| Equation(call(9, vec![f(i), f(j)]), v.clone());
        let a = Alignment::new(0, &eq(2, 3), false);
        let b = Alignment::new(1, &eq(3, 2), false);
        let (p, bindings) = generalize(&a, &b).unwrap();
        assert_eq!(bindings, vec![(2, 3), (3, 2)]);
        assert_eq!(p.fill(&[2, 3]), eq(2, 3));
        let (q, _) = generalize(
            &Alignment::new(0, &eq(2, 3), true),
            &Alignment::new(1, &eq(3, 2), true),
        )
        .unwrap();
        assert_eq!(p.canonical(), q.canonical());
    }

    #[test]
    fn reject_wrong_arity_and_inconsistent_renaming() {
        let x = Term::var(0);
        let y = Term::var(1);
        let a = Alignment::new(
            0,
            &Equation(call(1, vec![x.clone(), x.clone()]), x.clone()),
            false,
        );
        for args in [vec![x.clone()], vec![x.clone(), y]] {
            let b = Alignment::new(1, &Equation(call(2, args), x.clone()), false);
            assert!(generalize(&a, &b).is_none());
        }
    }
}
