//! Reference functions for labeling completed runs only.
use super::{table, Result};
use axio::{Arena, Observations};
use std::io::Write;
use std::path::Path;

type Reference = (&'static str, usize, fn(u64, u64) -> u64);
const PANEL: &[Reference] = &[
    ("predecessor", 1, |x, _| x.saturating_sub(1)),
    ("is_zero", 1, |x, _| u64::from(x == 0)),
    ("double", 1, |x, _| 2 * x),
    ("odd", 1, |x, _| x % 2),
    ("half_floor", 1, |x, _| x / 2),
    ("triangular", 1, |x, _| x * (x + 1) / 2),
    ("square", 1, |x, _| x * x),
    ("cube", 1, |x, _| x * x * x),
    ("power_of_two", 1, |x, _| 1 << x),
    ("factorial", 1, |x, _| (1..=x).product()),
    ("addition", 2, |x, y| x + y),
    ("truncated_subtraction", 2, |x, y| x.saturating_sub(y)),
    ("multiplication", 2, |x, y| x * y),
    ("power", 2, |x, y| x.pow(y as u32)),
    ("minimum", 2, u64::min),
    ("maximum", 2, u64::max),
    ("absolute_difference", 2, u64::abs_diff),
    ("equal", 2, |x, y| u64::from(x == y)),
    ("less_than", 2, |x, y| u64::from(x < y)),
];

fn tuples(n: usize, m: u64) -> impl Iterator<Item = (u64, u64)> {
    let last = if n == 1 { 0 } else { m };
    (0..=m).flat_map(move |x| (0..=last).map(move |y| (x, y)))
}

pub fn header(w: &mut impl Write) -> Result<()> {
    writeln!(
        w,
        "reference\tfunction\tarity\tmatches_5\tmatches_8\tunresolved_8\tfirst_id\tcost\tdefinition"
    )?;
    Ok(())
}

#[derive(Default, Clone)]
pub(super) struct Match {
    name: &'static str,
    check: &'static str,
    first: bool,
}

pub(super) fn measure(
    w: &mut impl Write,
    label: &str,
    a: &Arena,
    obs: &Observations,
) -> Result<Vec<Match>> {
    let mut labels = vec![Match::default(); a.ids().len()];
    for &(name, n, f) in PANEL {
        let expected: Vec<_> = tuples(n, 5).map(|(x, y)| f(x, y)).collect();
        let mut matched = 0;
        let mut confirmed = 0;
        let mut first = None;
        let mut unresolved = 0;
        if let Some(g) = obs
            .groups
            .iter()
            .find(|g| g.arity == n && g.outputs == expected)
        {
            matched = g.member_count;
            // Recheck every member. A representative alone can hide a split.
            for id in a
                .ids()
                .filter(|id| obs.membership[id.index()].as_ref().ok() == Some(&g.id))
            {
                let hit = &mut labels[id.index()];
                hit.name = name;
                let mut agrees = true;
                for (x, y) in tuples(n, 8) {
                    let input = [x, y];
                    let Ok(actual) = a.eval(id, &input[..n], 250_000_000) else {
                        hit.check = "unresolved";
                        unresolved += 1;
                        agrees = false;
                        break;
                    };
                    if actual != f(x, y) {
                        hit.check = "disagrees";
                        agrees = false;
                        break;
                    }
                }
                if agrees {
                    hit.check = "matches";
                    hit.first = first.is_none();
                    confirmed += 1;
                    first.get_or_insert(id);
                }
            }
        }
        write!(
            w,
            "{label}\t{name}\t{n}\t{matched}\t{confirmed}\t{unresolved}\t"
        )?;
        if let Some(id) = first {
            writeln!(w, "{}\t{}\t{}", id.index(), a.cost(id), a.render(id))?;
        } else {
            writeln!(w, "\t\t")?;
        }
    }
    Ok(labels)
}

/// Record every attempted definition in emission order, including failures.
/// Outputs are stored once per group, on the row named by the group ID.
pub fn record(
    dir: &Path,
    w: &mut impl Write,
    label: &str,
    a: &Arena,
    obs: &Observations,
) -> Result<()> {
    let labels = measure(w, label, a, obs)?;
    let name = if label == "followup" {
        "followup.tsv".to_owned()
    } else {
        format!("search/{label}.tsv")
    };
    let mut log = table(dir, &name)?;
    writeln!(
        log,
        "id\tcost\tarity\tdefinition\tgroup\tfailure\tinput\tbehavior\tmatch_5\tcheck_8\toutputs_5"
    )?;
    let mut groups = obs.groups.iter();
    for id in a.ids() {
        write!(
            log,
            "{}\t{}\t{}\t{}\t",
            id.index(),
            a.cost(id),
            a.definition(id).arity(),
            a.render(id)
        )?;
        let hit = &labels[id.index()];
        match &obs.membership[id.index()] {
            Ok(g) => {
                let status = if *g == id { "new" } else { "repeat" };
                write!(
                    log,
                    "{}\t\t\t{status}\t{}\t{}\t",
                    g.index(),
                    hit.name,
                    hit.check
                )?;
                if *g == id {
                    let group = groups.next().unwrap();
                    assert_eq!(group.id, id);
                    for (i, value) in group.outputs.iter().enumerate() {
                        if i > 0 {
                            write!(log, ",")?;
                        }
                        write!(log, "{value}")?;
                    }
                }
                writeln!(log)?;
            }
            Err(err) => writeln!(log, "\t{:?}\t{:?}\tfailed\t\t\t", err.reason, err.input)?,
        }
    }
    log.flush()?;
    if label == "followup" {
        let mut index = table(dir, "discoveries.md")?;
        writeln!(index, "# Experiment 02 — Second round of reuse\n")?;
        writeln!(index,"[Full search log](followup.tsv) · [All trials and misses](arithmetic.tsv) · [Promoted definitions](promotions.tsv)\n")?;
        writeln!(index,"Each entry is the first definition in search order that matched a reference on all inputs through 8. Labels were assigned after generation. Look up each f-number in the full log. Row numbers include the header.\n")?;
        writeln!(
            index,
            "| Log row | Function | First match | Cost | Definition |\n|---:|---|---|---:|---|"
        )?;
        for id in a.ids() {
            let hit = &labels[id.index()];
            if hit.first {
                writeln!(
                    index,
                    "| {} | f{} | {} | {} | `{}` |",
                    id.index() + 2,
                    id.index(),
                    hit.name.replace('_', " "),
                    a.cost(id),
                    a.render(id)
                )?;
            }
        }
        let failed = obs.membership.iter().filter(|r| r.is_err()).count();
        writeln!(
            index,
            "\n{} definitions, {} distinct sampled behaviors, {} incomplete evaluations.\n",
            labels.len(),
            obs.groups.len(),
            failed
        )?;
        writeln!(index,"In the log, `new` introduces an output vector and `repeat` points to an earlier row via `group`. A blank `match_5` means no match to the reference panel or an incomplete evaluation. `check_8` gives the larger-grid result for each candidate.")?;
        index.flush()?;
    }
    Ok(())
}
