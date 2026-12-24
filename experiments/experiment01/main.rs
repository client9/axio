use axio::{run, Config};
use std::{env, path::PathBuf, process::ExitCode, time::Instant};

const HELP: &str = "Usage: experiment01 --out NEW_DIRECTORY [options]
  --max-cost N                 1..10 (default 6)
  --max-arity N                1..4 (default 2)
  --sample-max N               0..15 inclusive (default 5)
  --fuel N                     positive units per input (default 10000)
  --max-nodes N                positive combined node limit (default 1000000)
  --max-observation-bytes N    positive vector budget (default 268435456)
  --help                       print this help";

fn execute() -> Result<(), Box<dyn std::error::Error>> {
    let mut config = Config::default();
    let mut out = None;
    let mut args = env::args_os().skip(1);
    let mut seen = std::collections::HashSet::new();
    while let Some(flag) = args.next() {
        let name = flag.to_str().ok_or("invalid option")?;
        if name == "--help" {
            println!("{HELP}");
            return Ok(());
        }
        if !seen.insert(name.to_owned()) {
            return Err(format!("duplicate option {name}").into());
        }
        let value = args
            .next()
            .ok_or_else(|| format!("expected a value for {name}"))?;
        if name == "--out" {
            if value.is_empty() || value.to_string_lossy().starts_with("--") {
                return Err("expected a directory after --out".into());
            }
            out = Some(PathBuf::from(value));
            continue;
        }
        let number = value
            .to_str()
            .ok_or("invalid numeric value")?
            .parse::<u64>()
            .map_err(|_| format!("invalid value for {name}"))?;
        match name {
            "--max-cost" => config.max_cost = number.try_into()?,
            "--max-arity" => config.max_arity = number.try_into()?,
            "--max-nodes" => config.max_nodes = number.try_into()?,
            "--sample-max" => config.sample_max = number.try_into()?,
            "--fuel" => config.fuel = number,
            "--max-observation-bytes" => config.max_observation_bytes = number,
            _ => return Err(format!("unknown option {name}").into()),
        }
    }
    let out = out.ok_or("--out is required")?;
    let start = Instant::now();
    run(&config, &out)?;
    eprintln!("Completed {} in {:?}", out.display(), start.elapsed());
    Ok(())
}

fn main() -> ExitCode {
    match execute() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Incomplete run: {e}");
            ExitCode::FAILURE
        }
    }
}
