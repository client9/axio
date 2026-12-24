//! Import the learned templates without fixed calls. Match whole equations.
use super::{
    archive::fingerprint,
    syntax::{Equation, Head, Term},
    Result,
};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write;
use std::fs;
use std::path::Path;

pub const FROZEN: &str = include_str!("frozen-05.tsv");

pub fn verify(root: &Path) -> Result<()> {
    for line in FROZEN.lines().skip(1) {
        let (name, expected) = line.split_once('\t').ok_or("bad manifest")?;
        if format!("{:016x}", fingerprint(&fs::read(root.join(name))?)) != expected {
            return Err(format!("changed Experiment 05 file: {name}").into());
        }
    }
    Ok(())
}

pub struct Template {
    pub name: String,
    pub support: usize,
    holes: Vec<usize>,
}

#[derive(Default)]
pub struct Library {
    pub templates: Vec<Template>,
    shapes: HashMap<String, Vec<usize>>,
}

/// Split a template into its shape and its placeholder sequence.
fn holes(name: &str) -> Result<(String, Vec<usize>)> {
    let mut parts = name.split("(?");
    let mut shape = String::from(parts.next().unwrap_or(""));
    let mut ids = vec![];
    for part in parts {
        let (id, rest) = part.split_once(' ').ok_or("bad placeholder")?;
        ids.push(id.parse()?);
        write!(shape, "(f {rest}")?;
    }
    Ok((shape, ids))
}

fn oriented(a: &Term, b: &Term) -> (String, Vec<usize>) {
    fn walk(t: &Term, names: &mut Vec<usize>, calls: &mut Vec<usize>, out: &mut String) {
        match t.0 {
            Head::Zero => out.push('0'),
            Head::Var(i) => {
                let n = names.iter().position(|&x| x == i).unwrap_or_else(|| {
                    names.push(i);
                    names.len() - 1
                });
                out.push_str(&format!("${n}"));
            }
            Head::Succ | Head::Call(_) => {
                if let Head::Call(i) = t.0 {
                    calls.push(i);
                    out.push_str("(f");
                } else {
                    out.push_str("(s");
                }
                for x in &t.1 {
                    out.push(' ');
                    walk(x, names, calls, out);
                }
                out.push(')');
            }
        }
    }
    let (mut names, mut calls, mut out) = (vec![], vec![], String::new());
    walk(a, &mut names, &mut calls, &mut out);
    out.push_str(" = ");
    walk(b, &mut names, &mut calls, &mut out);
    (out, calls)
}

/// Variables are numbered by first use on both sides, so equal shapes give a
/// one-to-one renaming. Placeholders may share an operation.
fn fits(holes: &[usize], calls: &[usize]) -> bool {
    let mut bound = HashMap::new();
    holes
        .iter()
        .zip(calls)
        .all(|(h, c)| bound.entry(h).or_insert(c) == &c)
}

impl Library {
    pub fn new(items: Vec<(String, usize)>) -> Result<Self> {
        let mut library = Self::default();
        for (name, support) in items {
            let (shape, holes) = holes(&name)?;
            library
                .shapes
                .entry(shape)
                .or_default()
                .push(library.templates.len());
            library.templates.push(Template {
                name,
                support,
                holes,
            });
        }
        Ok(library)
    }

    pub fn load(root: &Path) -> Result<Self> {
        let mut family = BTreeMap::new();
        for line in fs::read_to_string(root.join("families.tsv"))?
            .lines()
            .skip(1)
        {
            let mut f = line.split('\t');
            let mut next = || -> Result<usize> { Ok(f.next().ok_or("bad family row")?.parse()?) };
            family.insert(next()?, next()?);
        }
        let dir = root.join("extended/all");
        let mut pairs: BTreeMap<String, BTreeSet<(usize, usize)>> = BTreeMap::new();
        for line in fs::read_to_string(dir.join("support.tsv"))?.lines().skip(1) {
            let f: Vec<_> = line.split('\t').collect();
            let [name, _, _, _, _, bindings, cross] = f.as_slice() else {
                return Err("bad support row".into());
            };
            if *cross != "true" {
                continue;
            }
            let ids = bindings
                .split(|c: char| !c.is_ascii_digit())
                .filter(|s| !s.is_empty())
                .map(str::parse)
                .collect::<std::result::Result<Vec<usize>, _>>()?;
            for p in ids.chunks_exact(2) {
                let (a, b) = (family[&p[0]], family[&p[1]]);
                pairs
                    .entry((*name).into())
                    .or_default()
                    .insert((a.min(b), a.max(b)));
            }
        }
        let mut items = vec![];
        for line in fs::read_to_string(dir.join("templates.tsv"))?
            .lines()
            .skip(1)
        {
            let name = line.split('\t').next().unwrap_or("");
            if line.ends_with("\ttrue") && !name.contains("(f") {
                items.push((name.to_owned(), pairs[name].len()));
            }
        }
        Self::new(items)
    }

    /// The highest support among matching templates. The first listed wins ties.
    pub fn best(&self, eq: &Equation) -> Option<usize> {
        [oriented(&eq.0, &eq.1), oriented(&eq.1, &eq.0)]
            .iter()
            .flat_map(|(shape, calls)| {
                self.shapes
                    .get(shape)
                    .into_iter()
                    .flatten()
                    .copied()
                    .filter(|&t| fits(&self.templates[t].holes, calls))
            })
            .max_by_key(|&t| (self.templates[t].support, std::cmp::Reverse(t)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::syntax::{definitions, parse};

    #[test]
    fn one_to_one_variables_and_shared_operations() {
        let defs =
            definitions("function\tselected\tdefinition\n0\ttrue\t(def 2 $0)\n1\ttrue\t(def 2 $1)")
                .unwrap();
        let eq = |a, b| Equation(parse(a, &defs, 3).unwrap(), parse(b, &defs, 3).unwrap());
        let library = Library::new(vec![
            ("$0 = (?0 $0 (?1 0 $1))".into(), 2),
            ("$0 = (?0 $0 (?0 0 $1))".into(), 3),
        ])
        .unwrap();
        assert_eq!(library.best(&eq("$2", "(f0 $2 (f1 0 $0))")), Some(0));
        // Either orientation, and both placeholders bound to one operation.
        assert_eq!(library.best(&eq("(f1 $1 (f1 0 $2))", "$1")), Some(1));
        // Two template variables never collapse into one, nor split.
        assert_eq!(library.best(&eq("$0", "(f0 $0 (f1 0 $0))")), None);
        assert_eq!(library.best(&eq("$0", "(f0 $1 (f1 0 $2))")), None);
    }
}
