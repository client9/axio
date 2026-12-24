//! Experiment 04b. Enumerate small candidate lemmas from the grammar alone.
//! A separate plain retry gives the effect of another pass without invention.
use super::{
    archive::{Store, Trial},
    input::Input,
    language::Language,
    pattern::key,
    search::{PER_ARM, PER_GOAL},
    syntax::{Equation, Head, Term},
    transfer::auxiliary_shape,
    Output, Result,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

fn terms(ops: &[usize]) -> Vec<Term> {
    let mut layers = vec![vec![], vec![Term::zero(), Term::var(0), Term::var(1)]];
    for size in 2..=4 {
        let mut layer: Vec<_> = layers[size - 1]
            .iter()
            .map(|x| Term(Head::Succ, vec![x.clone()]))
            .collect();
        for &op in ops {
            for i in 1..size - 1 {
                for a in &layers[i] {
                    for b in &layers[size - i - 1] {
                        layer.push(Term(Head::Call(op), vec![a.clone(), b.clone()]));
                    }
                }
            }
        }
        layers.push(layer);
    }
    layers.into_iter().flatten().collect()
}

fn generate(dir: &Output, lang: &mut Language, input: &Input) -> Result<Vec<Equation>> {
    let mut log = String::from("term\tsyntax\tvalues_or_failure\n");
    let mut groups = BTreeMap::<Vec<u64>, Vec<Term>>::new();
    for (id, t) in terms(&lang.selected).into_iter().enumerate() {
        let v = lang.vector(&t)?;
        writeln!(log, "{id}\t{t}\t{v:?}")?;
        if let Ok(values) = v {
            groups.entry(values).or_default().push(t);
        }
    }
    dir.write("terms.tsv", &log)?;
    let mut seen: BTreeSet<_> = input.goals.iter().map(|g| key(&g.equation)).collect();
    let mut pool = BTreeMap::new();
    let mut log = String::from("lhs\trhs\tdecision\n");
    for group in groups.values() {
        for (i, x) in group.iter().enumerate() {
            for y in &group[i + 1..] {
                let eq = Equation(x.clone(), y.clone());
                let status = if !auxiliary_shape(&eq) {
                    "outside_grammar"
                } else {
                    let k = key(&eq);
                    if !seen.insert(k.clone()) {
                        "duplicate_or_original"
                    } else {
                        pool.insert((x.size() + y.size(), k), eq);
                        "propose"
                    }
                };
                writeln!(log, "{x}\t{y}\t{status}")?;
            }
        }
    }
    dir.write("matches.tsv", &log)?;
    let mut log = String::from("goal\tsize\tkey\tlhs\trhs\n");
    for (id, ((size, k), eq)) in pool.iter().enumerate() {
        writeln!(log, "{id}\t{size}\t{k}\t{}\t{}", eq.0, eq.1)?;
    }
    dir.write("goals.tsv", &log)?;
    Ok(pool.into_values().collect())
}

pub fn extend<'a>(
    dir: &Output,
    input: &'a Input,
    lang: &mut Language,
    base: Store<'a>,
    invent: bool,
) -> Result<Store<'a>> {
    let done: BTreeSet<_> = base.entries.iter().filter_map(|x| x.candidate).collect();
    let mut trial = Trial::new(dir.clone(), base)?;
    let mut proposed = 0;
    if invent {
        let aux = generate(dir, lang, input)?;
        proposed = aux.len();
        let mut limits = vec![PER_GOAL; aux.len()];
        for phase in ["aux1", "aux2"] {
            for (i, eq) in aux.iter().enumerate() {
                if limits[i] == 0 {
                    continue;
                }
                let budget = limits[i].min(PER_ARM - trial.spent);
                let before = trial.spent;
                if trial.attempt(input, lang, phase, i, eq, budget)? {
                    limits[i] = 0;
                } else {
                    limits[i] -= trial.spent - before;
                }
            }
        }
    }
    let aux_cost = trial.spent;
    let helpers = trial.store.entries.len() - done.len();
    let mut solved = 0;
    let mut open = String::from("candidate\tleft\tright\tlhs\trhs\n");
    for goal in &input.goals {
        if done.contains(&goal.candidate) {
            continue;
        }
        let budget = PER_GOAL.min(PER_ARM - (trial.spent - aux_cost));
        if trial.attempt(input, lang, "retry", goal.candidate, &goal.equation, budget)? {
            solved += 1;
        } else {
            writeln!(open, "{}", goal.row)?;
        }
    }
    let retries = input.goals.len() - done.len();
    let cost = trial.spent - aux_cost;
    let store = trial.finish()?;
    dir.write("open.tsv", &open)?;
    dir.write("summary.tsv",&format!("proposed\thelpers\thelper_expansions\tretries\tchecked\tretry_expansions\topen\n{proposed}\t{helpers}\t{aux_cost}\t{retries}\t{solved}\t{cost}\t{}\n",retries-solved))?;
    println!(
        "04b helpers={helpers}/{proposed} retries={solved}/{retries} expansions={aux_cost}+{cost}"
    );
    dir.write("COMPLETE", "")?;
    Ok(store)
}
