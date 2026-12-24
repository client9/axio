//! Label-free suite selection. Callers may print only the two counts until a
//! suite is opened.
use super::{
    language::calls,
    plan::Plan,
    syntax::{definitions, Definition, Head, Term},
    Result,
};
use axio::{enumerate, observe, Arena, FuncId};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write;

/// Structural classes shared by several archives, whatever their numbering.
#[derive(Default)]
pub struct Classes(HashMap<String, usize>);

impl Classes {
    pub fn assign(&mut self, defs: &[Definition]) -> Vec<usize> {
        let mut out: Vec<usize> = vec![];
        for d in defs {
            let text = format!(
                "{} {} {}",
                d.arity,
                relabel(&d.body, &out),
                d.step
                    .as_ref()
                    .map_or("-".into(), |s| relabel(s, &out).to_string())
            );
            let next = self.0.len();
            out.push(*self.0.entry(text).or_insert(next));
        }
        out
    }
}

fn relabel(t: &Term, classes: &[usize]) -> Term {
    let head = match t.0 {
        Head::Call(i) => Head::Call(classes[i]),
        h => h,
    };
    Term(head, t.1.iter().map(|x| relabel(x, classes)).collect())
}

fn erase(t: &Term) -> Term {
    if t.0 == Head::Succ {
        return erase(&t.1[0]);
    }
    Term(t.0, t.1.iter().map(erase).collect())
}

/// The Experiment 05 syntax test, with callees compared by definition.
pub fn skeleton(d: &Definition, classes: &[usize]) -> String {
    let show = |t: &Term| erase(&relabel(t, classes)).to_string();
    format!(
        "{} | {}",
        show(&d.body),
        d.step.as_ref().map_or("-".into(), show)
    )
}

/// The Experiment 05 grid test through 3, under either argument order.
pub fn signature(arena: &Arena, id: FuncId) -> Option<[Vec<u64>; 2]> {
    let grid = |flip: bool| -> Option<Vec<u64>> {
        (0..16)
            .map(|i| {
                let (x, y) = (i / 4, i % 4);
                let args = if flip { [y, x] } else { [x, y] };
                arena.eval(id, &args, 100_000).ok()
            })
            .collect()
    };
    let mut pair = [grid(false)?, grid(true)?];
    pair.sort();
    Some(pair)
}

pub fn closure(defs: &[Definition], id: usize) -> BTreeSet<usize> {
    let mut seen = BTreeSet::new();
    let mut stack = vec![id];
    while let Some(i) = stack.pop() {
        if seen.insert(i) {
            let mut direct = BTreeSet::new();
            calls(&defs[i].body, &mut direct);
            if let Some(s) = &defs[i].step {
                calls(s, &mut direct);
            }
            stack.extend(direct);
        }
    }
    seen
}

/// Merge pairs until the relation is transitively closed. Each family is
/// named by its lowest member.
pub fn families(ids: &[usize], related: impl Fn(usize, usize) -> bool) -> BTreeMap<usize, usize> {
    let mut family: BTreeMap<_, _> = ids.iter().map(|&i| (i, i)).collect();
    for (n, &i) in ids.iter().enumerate() {
        for &j in &ids[n + 1..] {
            let (a, b) = (family[&i], family[&j]);
            if a != b && related(i, j) {
                for f in family.values_mut() {
                    if *f == a || *f == b {
                        *f = a.min(b);
                    }
                }
            }
        }
    }
    family
}

/// Does the output vary with each input separately? Rows are ordered with the
/// second input fastest.
pub fn uses_both(outputs: &[u64], side: usize) -> bool {
    let cell = |x: usize, y: usize| outputs[x * side + y];
    let any = |f: &dyn Fn(usize, usize) -> bool| (0..side).any(|x| (0..side).any(|y| f(x, y)));
    any(&|x, y| cell(x, y) != cell(0, y)) && any(&|x, y| cell(x, y) != cell(x, 0))
}

pub struct Selection {
    defs: Vec<Definition>,
    text: Vec<String>,
    pub operations: usize,
    pub families: usize,
    representatives: Vec<usize>,
}

/// Remove operations that depend on a marked definition, including themselves.
pub fn exclude(defs: &[Definition], ids: Vec<usize>, marked: &HashSet<usize>) -> Vec<usize> {
    ids.into_iter()
        .filter(|&i| closure(defs, i).iter().all(|d| !marked.contains(d)))
        .collect()
}

pub fn select(plan: &Plan, old: &[Definition], old_arena: &Arena) -> Result<Selection> {
    let arena = enumerate(plan.suite_max_cost, 2, 1_000_000)?;
    let obs = observe(
        &arena,
        plan.observation_max,
        plan.observation_fuel,
        268_435_456,
    )?;
    let ids: Vec<_> = arena.ids().collect();
    let text: Vec<_> = ids.iter().map(|&i| arena.render(i)).collect();
    let mut archive = String::from("function\tselected\tdefinition\n");
    for (i, t) in text.iter().enumerate() {
        writeln!(archive, "{i}\tfalse\t{t}")?;
    }
    let defs = definitions(&archive)?;

    let mut classes = Classes::default();
    let old_class = classes.assign(old);
    let class = classes.assign(&defs);
    let old_ids: Vec<_> = old_arena.ids().collect();
    let mut old_syntax = HashSet::new();
    let mut old_grids = HashSet::new();
    for (i, d) in old.iter().enumerate().filter(|(_, d)| d.selected) {
        old_syntax.insert(skeleton(d, &old_class));
        old_grids.insert(signature(old_arena, old_ids[i]).ok_or("incomplete old operation")?);
    }
    let marked: HashSet<_> = defs
        .iter()
        .enumerate()
        .filter(|(i, d)| {
            d.arity == 2
                && (old_syntax.contains(&skeleton(d, &class))
                    || signature(&arena, ids[*i]).is_some_and(|s| old_grids.contains(&s)))
        })
        .map(|(i, _)| i)
        .collect();
    let side = plan.observation_max + 1;
    let binary = obs
        .groups
        .iter()
        .filter(|g| g.arity == 2 && uses_both(&g.outputs, side))
        .collect::<Vec<_>>();
    let kept = exclude(
        &defs,
        binary.iter().map(|g| g.id.index()).collect(),
        &marked,
    );
    let diverse: HashSet<_> = binary
        .iter()
        .filter(|g| g.outputs.iter().collect::<HashSet<_>>().len() >= plan.min_outputs)
        .map(|g| g.id.index())
        .collect();
    let kept: Vec<_> = kept.into_iter().filter(|i| diverse.contains(i)).collect();
    let facts: HashMap<_, _> = kept
        .iter()
        .map(|&i| {
            (
                i,
                (
                    skeleton(&defs[i], &class),
                    signature(&arena, ids[i]),
                    closure(&defs, i),
                ),
            )
        })
        .collect();
    let family = families(&kept, |i, j| {
        let (a, b) = (&facts[&i], &facts[&j]);
        a.0 == b.0 || (a.1.is_some() && a.1 == b.1) || a.2.contains(&j) || b.2.contains(&i)
    });
    let representatives: Vec<_> = family
        .values()
        .copied()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    Ok(Selection {
        defs,
        text,
        operations: kept.len(),
        families: representatives.len(),
        representatives,
    })
}

pub struct Suite {
    pub vocabulary: String,
    pub origin: String,
    pub archive_ids: BTreeSet<usize>,
}

impl Selection {
    /// Odd positions form A and even positions form B, counting from one.
    pub fn suite(&self, second: bool, size: usize) -> Result<Suite> {
        let chosen: BTreeSet<_> = self
            .representatives
            .iter()
            .take(2 * size)
            .skip(usize::from(second))
            .step_by(2)
            .copied()
            .collect();
        if chosen.len() != size {
            return Err("not enough families for a suite".into());
        }
        let archive_ids: BTreeSet<_> = chosen
            .iter()
            .flat_map(|&i| closure(&self.defs, i))
            .collect();
        let local: BTreeMap<_, _> = archive_ids.iter().zip(0..).map(|(&a, n)| (a, n)).collect();
        let mut vocabulary = String::from("function\tselected\tdefinition\n");
        let mut origin = String::from("function\tarchive\n");
        for (&id, &n) in &local {
            let definition = renumber(&self.text[id], &local)?;
            writeln!(vocabulary, "{n}\t{}\t{definition}", chosen.contains(&id))?;
            writeln!(origin, "{n}\t{id}")?;
        }
        Ok(Suite {
            vocabulary,
            origin,
            archive_ids,
        })
    }
}

pub fn renumber(text: &str, local: &BTreeMap<usize, usize>) -> Result<String> {
    let mut parts = text.split("(f");
    let mut out = String::from(parts.next().unwrap_or(""));
    for part in parts {
        let (id, rest) = part.split_once(' ').ok_or("bad call")?;
        let n = local
            .get(&id.parse::<usize>()?)
            .ok_or("missing definition")?;
        write!(out, "(f{n} {rest}")?;
    }
    Ok(out)
}
