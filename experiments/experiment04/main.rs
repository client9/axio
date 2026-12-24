//! Experiment 04. Proof checking is independent of search and finite observations.
mod checker;
mod input;
mod search;
mod syntax;

use checker::Book;
use input::{complete, Input};
use search::{Arm, DEPTH, PER_ARM, PER_GOAL};
use std::fmt::Write;
use std::fs::{self, File};
use std::path::Path;
use syntax::SIZE;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const ARMS: [Arm; 3] = [Arm::Unfold, Arm::Induction, Arm::Reuse];
const ATTEMPTS: &str =
    "pass\tcandidate\texpansions\tstatus\ttheorem\tchecker_nodes\tproof_bytes\tdependencies\n";

fn artifact(dir: &Path, name: &str, content: &str, replay: bool) -> Result<()> {
    let path = dir.join(name);
    if replay {
        if fs::read_to_string(&path)? != content {
            return Err(format!("replay mismatch in {}", path.display()).into());
        }
    } else {
        fs::write(path, content)?;
    }
    Ok(())
}

struct Certificate {
    induction: Option<usize>,
    body: String,
}

// The replay driver reads only the charged count and whether to expect a
// certificate. Rebuild all IDs, conclusions, dependencies and traces.
struct Replay<'a> {
    attempts: std::str::Lines<'a>,
    proofs: std::str::SplitTerminator<'a, &'static str>,
}

impl Replay<'_> {
    fn next(&mut self, remaining: &mut usize) -> Result<Option<Certificate>> {
        let line = self.attempts.next().ok_or("missing attempt")?;
        let fields: Vec<_> = line.split('\t').collect();
        let [_, _, cost, status, _, _, _, _] = fields.as_slice() else {
            return Err("bad attempt".into());
        };
        *remaining = remaining
            .checked_sub(cost.parse()?)
            .ok_or("budget exceeded")?;
        match *status {
            "exhausted" => Ok(None),
            "checked" => {
                let record = self.proofs.next().ok_or("missing certificate")?;
                let (header, body) = record.split_once('\n').ok_or("missing proof body")?;
                let induction = match header.rsplit('\t').next() {
                    Some("-") => None,
                    Some(i) => Some(i.parse()?),
                    None => return Err("missing induction field".into()),
                };
                Ok(Some(Certificate {
                    induction,
                    body: format!("{body}\n"),
                }))
            }
            _ => Err("invalid attempt status".into()),
        }
    }
}

fn run_arm(dir: &Path, input: &Input, arm: Arm, replay: bool) -> Result<String> {
    let name = arm.name();
    let mut attempts = String::from(ATTEMPTS);
    let mut certs = String::new();
    let mut trace = String::from("theorem\tnode\tcontext\trule\tlhs\trhs\n");
    let mut edges = String::from("theorem\tuses\n");
    let mut theorems = String::from("theorem\tpass\tinduction\tcandidate\tleft\tright\tlhs\trhs\n");
    let mut outcomes = String::from("candidate\tstatus\texpansions\ttheorem\n");
    let (logged, proofs);
    let mut reader = if replay {
        complete(dir)?;
        logged = fs::read_to_string(dir.join("attempts.tsv"))?;
        proofs = fs::read_to_string(dir.join("certificates.txt"))?;
        Some(Replay {
            attempts: logged
                .strip_prefix(ATTEMPTS)
                .ok_or("bad attempt header")?
                .lines(),
            proofs: proofs.split_terminator("\n\n"),
        })
    } else {
        fs::create_dir(dir)?;
        None
    };

    let mut book = Book::new(&input.defs);
    let mut spent = vec![0; input.goals.len()];
    let mut accepted = vec![None; input.goals.len()];
    let mut total = 0;
    let passes = if arm == Arm::Reuse { 2 } else { 1 };
    for pass in 1..=passes {
        for (i, goal) in input.goals.iter().enumerate() {
            let limit = (PER_GOAL - spent[i]).min(PER_ARM - total);
            if accepted[i].is_some() || limit == 0 {
                continue;
            }
            let mut remaining = limit;
            let proposal = if let Some(log) = &mut reader {
                log.next(&mut remaining)?
            } else {
                search::search(
                    &input.defs,
                    &goal.equation,
                    arm,
                    book.theorems(),
                    &mut remaining,
                )
                .map(|p| Certificate {
                    induction: p.induction,
                    body: p.body,
                })
            };
            let cost = limit - remaining;
            if cost == 0 {
                return Err("empty attempt".into());
            }
            total += cost;
            spent[i] += cost;
            let candidate = goal.candidate;
            write!(attempts, "{pass}\t{candidate}\t{cost}\t")?;
            let Some(proposal) = proposal else {
                writeln!(attempts, "exhausted\t\t0\t0\t0")?;
                continue;
            };
            let id = book.theorems().len();
            let Certificate { induction, body } = proposal;
            if induction.is_some() && arm == Arm::Unfold {
                return Err("induction in unfolding control".into());
            }
            let var = induction.map_or("-".into(), |i| i.to_string());
            let header = format!("04-v1\t{}\t{name}\t{id}\t{candidate}\t{var}", input.source);
            let checked = match book.check(&goal.equation, induction, &body) {
                Ok(checked) => checked,
                Err(e) => {
                    if !replay {
                        writeln!(attempts, "invalid-certificate\t\t\t{}\t", body.len())?;
                        fs::write(dir.join("attempts.tsv"), attempts)?;
                        fs::write(dir.join("invalid.txt"), format!("{header}\n{body}\n{e}\n"))?;
                    }
                    return Err(format!("{header}: {e}").into());
                }
            };
            if arm != Arm::Reuse && !checked.dependencies.is_empty() {
                return Err("lemma in control".into());
            }
            accepted[i] = Some(id);
            writeln!(
                attempts,
                "checked\t{id}\t{}\t{}\t{}",
                checked.nodes,
                body.len(),
                checked.dependencies.len()
            )?;
            writeln!(certs, "{header}\n{body}")?;
            writeln!(theorems, "{id}\t{pass}\t{var}\t{}", goal.row)?;
            for dep in checked.dependencies {
                writeln!(edges, "{id}\t{dep}")?;
            }
            for line in checked.trace.lines() {
                writeln!(trace, "{id}\t{line}")?;
            }
        }
    }

    let mut unattempted = 0;
    for (i, goal) in input.goals.iter().enumerate() {
        let status = if accepted[i].is_some() {
            "checked"
        } else if spent[i] == 0 {
            unattempted += 1;
            "unattempted"
        } else {
            "exhausted"
        };
        writeln!(
            outcomes,
            "{}\t{status}\t{}\t{}",
            goal.candidate,
            spent[i],
            accepted[i].map_or(String::new(), |id| id.to_string())
        )?;
    }
    for (file, content) in [
        ("attempts.tsv", attempts),
        ("outcomes.tsv", outcomes),
        ("theorems.tsv", theorems),
        ("certificates.txt", certs),
        ("trace.tsv", trace),
        ("dependencies.tsv", edges),
    ] {
        artifact(dir, file, &content, replay)?;
    }
    if !replay {
        File::create_new(dir.join("COMPLETE"))?;
    }
    let n = book.theorems().len();
    let exhausted = input.goals.len() - n - unattempted;
    println!(
        "{} {name} checked={n} exhausted={exhausted} unattempted={unattempted} expansions={total}",
        input.source
    );
    Ok(format!("| [{name}]({name}/outcomes.tsv#L2) | {n} | {exhausted} | {unattempted} | {total} | [theorems]({name}/theorems.tsv#L2) · [proofs]({name}/certificates.txt#L1) · [trace]({name}/trace.tsv#L2) · [edges]({name}/dependencies.tsv) |\n"))
}

fn run(source: &Path, out: &Path, replay: bool) -> Result<()> {
    complete(source)?;
    let modes = ["pilot", "main"];
    for mode in modes {
        complete(&source.join(mode))?;
    }
    let mut inputs = vec![];
    for mode in modes {
        inputs.push((mode, input::load(&source.join(mode), mode, replay)?));
    }
    if !replay {
        fs::create_dir(out)?;
    }
    for (mode, input) in inputs {
        let dir = out.join(mode);
        if !replay {
            fs::create_dir(&dir)?;
        }
        let config = format!("key\tvalue\nversion\t1\nsource\t{}\nvariables\t3\npath_depth\t{DEPTH}\nmax_size\t{SIZE}\nper_goal\t{PER_GOAL}\nper_arm\t{PER_ARM}\nreuse_passes\t2\n",input.source);
        artifact(&dir, "config.tsv", &config, replay)?;
        artifact(&dir, "vocabulary.tsv", &input.vocabulary, replay)?;
        artifact(&dir, "goals.tsv", &input.queue, replay)?;
        let mut index = format!("# Experiment 04 · {mode}\n\n[Goals](goals.tsv#L2) from `{}` · [Definitions](vocabulary.tsv#L2) · [Limits](config.tsv)\n\n| Arm | Checked | Exhausted | Unattempted | Expansions | Evidence |\n|---|---:|---:|---:|---:|---|\n",input.source);
        for arm in ARMS {
            index.push_str(&run_arm(&dir.join(arm.name()), &input, arm, replay)?);
        }
        index.push_str("\nTheorem IDs start at zero within each arm. Join the candidate column to the goals. Exhaustion leaves the equation open.\n");
        artifact(&dir, "index.md", &index, replay)?;
        if !replay {
            File::create_new(dir.join("COMPLETE"))?;
        }
    }
    if !replay {
        File::create_new(out.join("COMPLETE"))?;
    }
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [flag, run04] if flag == "--replay" => run(Path::new(run04), Path::new(run04), true),
        [run03, out] => run(Path::new(run03), Path::new(out), false),
        _ => Err("usage: experiment04 RUN03 NEW_DIRECTORY | --replay RUN04".into()),
    }
}

#[cfg(test)]
mod tests;
