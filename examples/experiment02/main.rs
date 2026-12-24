//! Fixed protocol. Arithmetic labels live in the post-search observer.
mod observer;

use axio::vocabulary::{diversity_winner, second_round, shortlist};
use axio::{
    enumerate, enumerate_with_reuse, observe, Arena, Definition, Expr, ExprId, FuncId, Observations,
};
use std::collections::{BTreeMap, HashSet};
use std::error::Error;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn grid(a: &Arena, m: usize) -> Result<Observations> {
    let obs = observe(a, m, 10_000, 268_435_456)?;
    if obs.membership.iter().any(|r| r.is_err()) {
        return Err(format!("incomplete evaluation at M={m}").into());
    }
    Ok(obs)
}

// Expand the cost of each call as in Experiment 01. The eligible callees
// contain no calls themselves, so replacing them cannot double-count savings.
fn count_uses(a: &Arena, id: FuncId, counts: &mut [usize]) {
    fn visit(a: &Arena, e: ExprId, counts: &mut [usize]) {
        match a.expr(e) {
            Expr::Zero | Expr::Var(_) => {}
            Expr::Succ(x) => visit(a, *x, counts),
            Expr::Call(f, args) => {
                counts[f.index()] += 1;
                count_uses(a, *f, counts);
                for &x in args {
                    visit(a, x, counts);
                }
            }
        }
    }
    match a.definition(id) {
        Definition::Direct { body, .. } => visit(a, body, counts),
        Definition::Recursive { base, step, .. } => {
            visit(a, base, counts);
            visit(a, step, counts);
        }
    }
}

// Count one minimum-cost construction per sampled behavior. Changing tie
// direction tests the influence of the choice of representative.
fn uses(
    a: &Arena,
    obs: &Observations,
    layers: std::ops::RangeInclusive<usize>,
    last: bool,
) -> Vec<usize> {
    let mut representatives = BTreeMap::new();
    for id in a.ids() {
        let group = *obs.membership[id.index()].as_ref().unwrap();
        if layers.contains(&a.cost(group)) && a.cost(id) == a.cost(group) {
            let rep = representatives.entry(group).or_insert(id);
            if last {
                *rep = id;
            }
        }
    }
    let mut counts = vec![0; a.ids().len()];
    for id in representatives.into_values() {
        count_uses(a, id, &mut counts);
    }
    counts
}

#[derive(Debug, PartialEq)]
struct Choice {
    diversity: FuncId,
    frequency: FuncId,
    compression: FuncId,
}

fn savings(a: &Arena, id: FuncId, counts: &[usize]) -> i64 {
    let cost = a.cost(id) as i64;
    (cost - 1) * counts[id.index()] as i64 - cost
}

fn choose(a: &Arena, candidates: &[(FuncId, usize)], counts: &[usize]) -> Choice {
    // Prefer smaller IDs on exact ties. No reference tables or test examples.
    let best = |score: &dyn Fn(FuncId, usize) -> i64| {
        candidates
            .iter()
            .max_by_key(|&&(id, range)| (score(id, range), std::cmp::Reverse(id)))
            .unwrap()
            .0
    };
    Choice {
        diversity: diversity_winner(candidates).0,
        frequency: best(&|id, _| counts[id.index()] as i64),
        compression: best(&|id, _| savings(a, id, counts)),
    }
}

fn table(dir: &Path, name: &str) -> std::io::Result<BufWriter<File>> {
    File::create_new(dir.join(name)).map(BufWriter::new)
}

fn followup(
    dir: &Path,
    winner: FuncId,
    threshold: usize,
    witnesses: &mut impl Write,
) -> Result<()> {
    // Exploratory follow-up, separate from the equal-budget comparisons.
    let first = [winner];
    let (stage, promoted) = second_round(winner, threshold)?;
    let mut promotions = table(dir, "promotions.tsv")?;
    writeln!(promotions, "id\tcost\tdistinct_outputs\tdefinition")?;
    let mut next = vec![];
    for (id, n) in promoted {
        next.push(id);
        writeln!(
            promotions,
            "{}\t{}\t{n}\t{}",
            id.index(),
            stage.cost(id),
            stage.render(id)
        )?;
    }
    promotions.flush()?;
    let followup = enumerate_with_reuse(&[(4, &first), (6, &next)], 8, usize::MAX)?;
    let follow_obs = observe(&followup, 5, 100_000, 268_435_456)?;
    observer::record(dir, witnesses, "followup", &followup, &follow_obs)?;
    Ok(())
}

fn experiment(dir: &Path) -> Result<()> {
    fs::create_dir(dir)?;
    fs::create_dir(dir.join("search"))?;

    // No cost-nine or cost-ten program is in the selection archive.
    let train = enumerate(8, 2, 1_000_000)?;
    let training = grid(&train, 5)?;
    let candidates = shortlist(&train, &training, 4);
    let counts = uses(&train, &training, 5..=8, false);
    let choice = choose(&train, &candidates, &counts);
    let reverse = choose(&train, &candidates, &uses(&train, &training, 5..=8, true));
    let mut policies = table(dir, "policies.tsv")?;
    writeln!(policies, "policy\tfirst_ties\tlast_ties")?;
    for (name, first, last) in [
        ("diversity", choice.diversity, reverse.diversity),
        ("frequency", choice.frequency, reverse.frequency),
        ("compression", choice.compression, reverse.compression),
    ] {
        writeln!(policies, "{name}\t{}\t{}", first.index(), last.index())?;
    }
    policies.flush()?;

    let known: HashSet<_> = training
        .groups
        .iter()
        .map(|g| (g.arity, g.outputs.as_slice()))
        .collect();
    let baseline = enumerate(9, 2, 1_000_000)?;
    let budget = baseline.ids().len();
    let full = enumerate(10, 2, 1_000_000)?;
    let full_grid = grid(&full, 5)?;
    let held = uses(&full, &full_grid, 9..=10, false);
    let mut trials = table(dir, "trials.tsv")?;
    writeln!(
        trials,
        concat!(
            "reference\tdefinition\tarity\tcost\tdistinct_outputs\ttrain_uses\ttrain_net",
            "\theld_uses\theld_net\tdefinitions\tlast_cost\tgroups\toutside_training"
        )
    )?;
    let mut witnesses = table(dir, "arithmetic.tsv")?;
    observer::header(&mut witnesses)?;
    observer::record(dir, &mut witnesses, "full10", &full, &full_grid)?;
    // Exhaust the one-slot lottery, including every matched random control.
    for option in std::iter::once(None).chain(candidates.iter().copied().map(Some)) {
        let trial;
        let (label, a) = if let Some((id, range)) = option {
            trial = enumerate_with_reuse(&[(4, &[id])], 9, budget)?;
            assert_eq!(trial.render(id), train.render(id));
            write!(
                trials,
                "{}\t{}\t{}\t{}\t{range}\t{}\t{}\t{}\t{}\t",
                id.index(),
                train.render(id),
                train.definition(id).arity(),
                train.cost(id),
                counts[id.index()],
                savings(&train, id, &counts),
                held[id.index()],
                savings(&train, id, &held)
            )?;
            (id.index().to_string(), &trial)
        } else {
            write!(trials, "baseline\t\t\t\t\t\t0\t\t0\t")?;
            ("baseline".to_string(), &baseline)
        };
        assert_eq!(a.ids().len(), budget);
        let obs = grid(a, 5)?;
        let novel = obs
            .groups
            .iter()
            .filter(|g| !known.contains(&(g.arity, g.outputs.as_slice())))
            .count();
        writeln!(
            trials,
            "{budget}\t{}\t{}\t{novel}",
            a.cost(a.ids().last().unwrap()),
            obs.groups.len()
        )?;
        observer::record(dir, &mut witnesses, &label, a, &obs)?;
    }
    trials.flush()?;
    let threshold = candidates.iter().map(|(_, n)| *n).max().unwrap();
    followup(dir, choice.diversity, threshold, &mut witnesses)?;
    witnesses.flush()?;
    File::create_new(dir.join("COMPLETE"))?;
    Ok(())
}

fn main() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let dir = args.next().ok_or("expected a fresh output directory")?;
    if args.next().is_some() {
        return Err("expected a single directory".into());
    }
    experiment(Path::new(&dir))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choices_and_first_reuse() -> Result<()> {
        let train = enumerate(8, 2, 1_000_000)?;
        let training = grid(&train, 5)?;
        let candidates = shortlist(&train, &training, 4);
        assert_eq!(candidates.len(), 35);
        let counts = uses(&train, &training, 5..=8, false);
        let choice = choose(&train, &candidates, &counts);
        assert_eq!(
            choice,
            choose(&train, &candidates, &uses(&train, &training, 5..=8, true))
        );
        assert_eq!(train.render(choice.diversity), "(rec 2 $0 (s $2))");
        assert_eq!(train.render(choice.frequency), "(rec 1 0 $0)");
        assert_eq!(choice.frequency, choice.compression);
        assert_eq!(savings(&train, choice.compression, &counts), 57);
        let stage = enumerate_with_reuse(&[(4, &[choice.diversity])], 6, usize::MAX)?;
        let obs = grid(&stage, 5)?;
        let threshold = candidates.iter().map(|(_, n)| *n).max().unwrap();
        let next: Vec<_> = shortlist(&stage, &obs, 6)
            .into_iter()
            .filter(|(_, n)| *n > threshold)
            .collect();
        assert_eq!(next.len(), 7);
        assert!(next.iter().any(|&(id, _)| stage.render(id)
            == format!("(rec 2 0 (f{} $0 $2))", choice.diversity.index())));
        let mut result = Vec::new();
        let hits = observer::measure(&mut result, "trial", &stage, &obs)?;
        assert_eq!(hits.len(), stage.ids().len());
        assert!(String::from_utf8(result)?
            .lines()
            .any(|s| s.starts_with("trial\tmultiplication\t2\t2\t2\t0\t")));
        Ok(())
    }
}
