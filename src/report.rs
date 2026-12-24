use crate::{enumerate, observe, Arena, Definition, EvalError, Observations};
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::Path;

#[derive(Debug)]
pub struct Config {
    pub max_cost: usize,
    pub max_arity: usize,
    pub max_nodes: usize,
    pub sample_max: usize,
    pub fuel: u64,
    pub max_observation_bytes: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            max_cost: 6,
            max_arity: 2,
            max_nodes: 1_000_000,
            sample_max: 5,
            fuel: 10_000,
            max_observation_bytes: 268_435_456,
        }
    }
}

#[derive(Default, Clone)]
struct Counts {
    direct: usize,
    recursive: usize,
    complete: usize,
    new_groups: usize,
    repeat_members: usize,
    overflow: usize,
    fuel_exhausted: usize,
}

/// Create a fresh directory. Consumers should ignore any run without COMPLETE.
pub fn run(config: &Config, out: &Path) -> Result<(), Box<dyn std::error::Error>> {
    crate::observe::validate_grid(config.sample_max, config.fuel, config.max_observation_bytes)?;
    if out.try_exists()? {
        return Err(format!("output path already exists: {}", out.display()).into());
    }
    let arena = enumerate(config.max_cost, config.max_arity, config.max_nodes)?;
    let obs = observe(
        &arena,
        config.sample_max,
        config.fuel,
        config.max_observation_bytes,
    )?;
    fs::create_dir(out).map_err(|e| format!("cannot create {}: {e}", out.display()))?;
    write_tables(config, out, &arena, &obs)?;
    File::create_new(out.join("COMPLETE"))?;
    Ok(())
}

fn vector(w: &mut impl Write, values: &[u64]) -> io::Result<()> {
    for (i, x) in values.iter().enumerate() {
        if i != 0 {
            write!(w, ",")?;
        }
        write!(w, "{x}")?;
    }
    Ok(())
}

fn write_tables(c: &Config, out: &Path, a: &Arena, obs: &Observations) -> io::Result<()> {
    let table = |name: &str| File::create_new(out.join(name)).map(BufWriter::new);
    let mut config = table("config.tsv")?;
    writeln!(config, "key\tvalue")?;
    writeln!(config, "cost_model_version\t1")?;
    writeln!(config, "format_version\t1")?;
    writeln!(config, "fuel\t{}", c.fuel)?;
    writeln!(config, "max_arity\t{}", c.max_arity)?;
    writeln!(config, "max_cost\t{}", c.max_cost)?;
    writeln!(config, "max_nodes\t{}", c.max_nodes)?;
    writeln!(config, "max_observation_bytes\t{}", c.max_observation_bytes)?;
    writeln!(config, "sample_max\t{}", c.sample_max)?;
    config.flush()?;

    let mut counts = vec![vec![Counts::default(); c.max_arity + 1]; c.max_cost + 1];
    let mut functions = table("functions.tsv")?;
    writeln!(
        functions,
        "id\tcost\tarity\tdefinition\tstatus\tgroup\tfailed_input"
    )?;
    for id in a.ids() {
        let def = a.definition(id);
        let n = def.arity();
        let k = a.cost(id);
        let row = &mut counts[k][n];
        match def {
            Definition::Direct { .. } => row.direct += 1,
            Definition::Recursive { .. } => row.recursive += 1,
        }
        write!(functions, "{}\t{k}\t{n}\t{}\t", id.index(), a.render(id))?;
        match &obs.membership[id.index()] {
            Ok(group) => {
                row.complete += 1;
                if id == *group {
                    row.new_groups += 1;
                } else {
                    row.repeat_members += 1;
                }
                writeln!(functions, "ok\t{}\t", group.index())?;
            }
            Err(failure) => {
                let status = match failure.reason {
                    EvalError::Overflow => {
                        row.overflow += 1;
                        "overflow"
                    }
                    EvalError::FuelExhausted => {
                        row.fuel_exhausted += 1;
                        "fuel_exhausted"
                    }
                };
                write!(functions, "{status}\t\t")?;
                vector(&mut functions, &failure.input)?;
                writeln!(functions)?;
            }
        }
    }
    functions.flush()?;
    let mut groups = table("groups.tsv")?;
    writeln!(groups, "group\tarity\tfirst_cost\tmember_count\toutputs")?;
    for group in &obs.groups {
        write!(
            groups,
            "{}\t{}\t{}\t{}\t",
            group.id.index(),
            group.arity,
            a.cost(group.id),
            group.member_count
        )?;
        vector(&mut groups, &group.outputs)?;
        writeln!(groups)?;
    }
    groups.flush()?;

    let mut summary = table("summary.tsv")?;
    writeln!(
        summary,
        "cost\tarity\tdirect\trecursive\tcomplete\tnew_groups\trepeat_members\toverflow\tfuel_exhausted"
    )?;
    for (k, layer) in counts.iter().enumerate().skip(1) {
        for (n, r) in layer.iter().enumerate().skip(1) {
            assert_eq!(
                r.direct + r.recursive,
                r.complete + r.overflow + r.fuel_exhausted
            );
            assert_eq!(r.complete, r.new_groups + r.repeat_members);
            writeln!(
                summary,
                "{k}\t{n}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                r.direct,
                r.recursive,
                r.complete,
                r.new_groups,
                r.repeat_members,
                r.overflow,
                r.fuel_exhausted
            )?;
        }
    }
    summary.flush()
}
