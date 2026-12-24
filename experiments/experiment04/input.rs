//! Experiment 03 v1 import. Discard observations before crossing into proof code.
use super::syntax::{definitions, parse, Definition, Equation, Term, WIDTH};
use super::Result;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

pub struct Goal {
    pub candidate: usize,
    pub equation: Equation,
    pub row: String,
}

pub struct Input {
    pub source: String,
    pub defs: Vec<Definition>,
    pub goals: Vec<Goal>,
    pub vocabulary: String,
    pub queue: String,
}

pub fn complete(dir: &Path) -> Result<()> {
    let marker = dir.join("COMPLETE");
    if !marker.is_file() || marker.metadata()?.len() != 0 {
        return Err(format!("incomplete run: {}", dir.display()).into());
    }
    Ok(())
}

fn rows<'a>(text: &'a str, header: &str) -> Result<impl Iterator<Item = &'a str>> {
    let mut lines = text.lines();
    if lines.next() != Some(header) {
        return Err(format!("expected header {header:?}").into());
    }
    Ok(lines)
}

fn config(text: &str, mode: &str) -> Result<()> {
    let mut settings = HashMap::new();
    for line in rows(text, "key\tvalue")? {
        let (k, v) = line.split_once('\t').ok_or("bad config")?;
        if settings.insert(k, v).is_some() {
            return Err("duplicate config key".into());
        }
    }
    for (key, value) in [
        ("version", "1"),
        ("mode", mode),
        ("variables", "3"),
        ("max_size", "5"),
    ] {
        if settings.get(key) != Some(&value) {
            return Err(format!("wrong source {key}").into());
        }
    }
    Ok(())
}

fn term(text: &str, defs: &[Definition]) -> Result<Term> {
    let t = parse(text, defs, WIDTH)?;
    if !t.available(defs) || t.size() > 5 {
        return Err("outside source language".into());
    }
    Ok(t)
}

fn terms(text: &str, defs: &[Definition]) -> Result<Vec<Term>> {
    let mut archive = Vec::new();
    let mut seen = HashSet::new();
    for line in rows(text, "id\tsize\tterm\toccurrences\tgroup_1\tgroup_2")? {
        let fields: Vec<_> = line.split('\t').collect();
        let [id, size, syntax, _, _, _] = fields.as_slice() else {
            return Err("bad term row".into());
        };
        let t = term(syntax, defs)?;
        if id.parse::<usize>()? != archive.len()
            || t.size() != size.parse::<usize>()?
            || !seen.insert(*syntax)
        {
            return Err("inconsistent term archive".into());
        }
        archive.push(t);
    }
    Ok(archive)
}

fn goals(text: &str, defs: &[Definition], archive: Option<&[Term]>) -> Result<Vec<Goal>> {
    let mut goals = Vec::<Goal>::new();
    let mut pairs = HashSet::new();
    for row in rows(text, "candidate\tleft\tright\tlhs\trhs")? {
        let fields: Vec<_> = row.split('\t').collect();
        let [id, a, b, lhs, rhs] = fields.as_slice() else {
            return Err("bad goal row".into());
        };
        let candidate = id.parse()?;
        let (a, b) = (a.parse::<usize>()?, b.parse::<usize>()?);
        let equation = Equation(term(lhs, defs)?, term(rhs, defs)?);
        if goals.last().is_some_and(|g| g.candidate >= candidate)
            || a == b
            || equation.0 == equation.1
            || !pairs.insert((a.min(b), a.max(b)))
        {
            return Err("duplicate or unordered goal".into());
        }
        if let Some(terms) = archive {
            if terms.get(a) != Some(&equation.0) || terms.get(b) != Some(&equation.1) {
                return Err(format!("candidate {candidate}: term ID does not match syntax").into());
            }
        }
        goals.push(Goal {
            candidate,
            equation,
            row: row.to_owned(),
        });
    }
    Ok(goals)
}

pub fn load(dir: &Path, mode: &str, replay: bool) -> Result<Input> {
    let (n_defs, n_terms, n_goals) = match mode {
        "pilot" => (48, 308, 327),
        "main" => (385, 9492, 1250),
        _ => return Err("unknown mode".into()),
    };
    let vocabulary = fs::read_to_string(dir.join("vocabulary.tsv"))?;
    let defs = definitions(&vocabulary)?;
    if defs.len() != n_defs {
        return Err("wrong vocabulary length".into());
    }
    let (queue, archive) = if replay {
        (fs::read_to_string(dir.join("goals.tsv"))?, None)
    } else {
        config(&fs::read_to_string(dir.join("config.tsv"))?, mode)?;
        let archive = terms(&fs::read_to_string(dir.join("terms.tsv"))?, &defs)?;
        if archive.len() != n_terms {
            return Err("wrong term count".into());
        }
        (
            fs::read_to_string(dir.join("proof_queue.tsv"))?,
            Some(archive),
        )
    };
    let goals = goals(&queue, &defs, archive.as_deref())?;
    if goals.len() != n_goals {
        return Err("wrong queue length".into());
    }
    // Stable FNV-1a identifier for the exact frozen proof input, independent of paths.
    let id = vocabulary
        .bytes()
        .chain(queue.bytes())
        .fold(0xcbf29ce484222325u64, |hash, b| {
            (hash ^ u64::from(b)).wrapping_mul(0x100000001b3)
        });
    Ok(Input {
        source: format!("03-v1/{mode}/{id:016x}"),
        defs,
        goals,
        vocabulary,
        queue,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validate_projection() {
        let cfg = "key\tvalue\nversion\t1\nmode\tpilot\nvariables\t3\nmax_size\t5";
        config(cfg, "pilot").unwrap();
        assert!(config(cfg, "main").is_err());
        assert!(config(&cfg.replace("variables\t3", "variables\t4"), "pilot").is_err());
        assert!(config(&cfg.replace("version\t1", "version\t2"), "pilot").is_err());
        let ts =
            "id\tsize\tterm\toccurrences\tgroup_1\tgroup_2\n0\t1\t0\t0\t1\t2\n1\t1\t$0\t0\t2\t3";
        let archive = terms(ts, &[]).unwrap();
        assert_eq!(
            archive,
            terms(&ts.replace("2\t3", "ignored\tignored"), &[]).unwrap()
        );
        let q = "candidate\tleft\tright\tlhs\trhs\n3\t0\t1\t0\t$0";
        goals(q, &[], Some(&archive)).unwrap();
        for bad in [
            q.replace("0\t1", "1\t0"),
            q.replace("$0", "$1"),
            q.replace("0\t1", "0\t2"),
        ] {
            assert!(goals(&bad, &[], Some(&archive)).is_err());
        }
    }
}
