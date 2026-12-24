//! Paired experiment on a frozen archive. Reuse the exact Experiment 04
//! checker, import contract, syntax and search without changing its protocol.
mod archive;
#[path = "../experiment04/checker.rs"]
mod checker;
mod extension;
#[path = "../experiment04/input.rs"]
mod input;
mod language;
mod pattern;
#[path = "../experiment04/search.rs"]
mod search;
#[path = "../experiment04/syntax.rs"]
mod syntax;
mod transfer;

use archive::Store;
use language::Language;
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Clone)]
struct Output {
    path: PathBuf,
    replay: bool,
}

impl Output {
    fn sub(&self, name: &str) -> Result<Self> {
        let path = self.path.join(name);
        if !self.replay {
            fs::create_dir(&path)?;
        }
        Ok(Self {
            path,
            replay: self.replay,
        })
    }
    fn write(&self, name: &str, content: &str) -> Result<()> {
        let path = self.path.join(name);
        if self.replay {
            if fs::read_to_string(&path)? != content {
                return Err(format!("replay mismatch in {}", path.display()).into());
            }
        } else {
            fs::write(path, content)?;
        }
        Ok(())
    }
}

fn provenance(out: &Output, store: &Store) -> Result<()> {
    let mut text = String::from("theorem\tcandidate\ttransitive_operations\tlhs\trhs\n");
    for (id, (entry, eq)) in store.entries.iter().zip(store.book.theorems()).enumerate() {
        let c = entry.candidate.map_or("aux".into(), |i| i.to_string());
        writeln!(
            text,
            "{id}\t{c}\t{:?}\t{}\t{}",
            entry.operations, eq.0, eq.1
        )?;
    }
    out.write("provenance.tsv", &text)
}

fn run(root: &Path, path: &Path, replay: bool) -> Result<()> {
    archive::verify(root)?;
    input::complete(root)?;
    input::complete(&root.join("main"))?;
    input::complete(&root.join("pilot"))?;
    let input = input::load(&root.join("main"), "main", true)?;
    let mut lang = Language::new(&input.defs)?;
    let store = Store::baseline(root, &input, &lang)?;
    if replay {
        input::complete(path)?;
    } else {
        fs::create_dir(path)?;
    }
    let dir = Output {
        path: path.into(),
        replay,
    };
    dir.write("config.tsv", include_str!("plan.tsv"))?;
    dir.write("frozen-04.tsv", archive::FROZEN)?;
    dir.write("vocabulary.tsv", &input.vocabulary)?;
    dir.write("goals.tsv", &input.queue)?;
    let mut families = String::from("function\tfamily\tdefinition_closure\n");
    for (&f, &id) in &lang.family {
        writeln!(families, "{f}\t{id}\t{:?}", lang.closure(f))?;
    }
    dir.write("families.tsv", &families)?;
    let before = dir.sub("baseline")?;
    provenance(&before, &store)?;
    let initial = store.entries.len();
    let old = transfer::measure(&before, &input, &mut lang, &store)?;
    let b = dir.sub("04b")?;
    let plain = Store::baseline(root, &input, &lang)?;
    let control = extension::extend(&b.sub("plain")?, &input, &mut lang, plain, false)?;
    let extended = extension::extend(&b.sub("augmented")?, &input, &mut lang, store, true)?;
    let after = dir.sub("extended")?;
    provenance(&after, &extended)?;
    let new = transfer::measure(&after, &input, &mut lang, &extended)?;
    compare(&dir, &old, &new)?;
    let count = |s: &Store| s.entries.iter().filter(|e| e.candidate.is_some()).count();
    let index=format!("# Experiment 05 · paired comparison

[Experiment 04](baseline/provenance.tsv#L2) supplied {initial} proofs. [Plain retry](04b/plain/summary.tsv#L2) reached {} and [auxiliary lemmas](04b/augmented/summary.tsv#L2) reached {}.

| Archive | Eligible patterns | Transfer |
|---|---:|---|
| [Baseline](baseline/all/templates.tsv#L2) | {} | [Folds](baseline/summary.tsv#L2) |
| [Extended](extended/all/templates.tsv#L2) | {} | [Folds](extended/summary.tsv#L2) |

[Changes](changes.tsv) · [Matched attempts](comparison.tsv#L2) · [Changed predictions](predictions.tsv#L2) · [Families](families.tsv#L2) · [Limits](config.tsv#L2)

Transfer uses the {} arm in isolation. Shared definitions make this comparison exploratory.
",count(&control),count(&extended),old.discovery.len(),new.discovery.len(),search::Arm::Induction.name());
    dir.write("index.md", &index)?;
    dir.write("COMPLETE", "")?;
    println!(
        "checked source patterns {} -> {}",
        old.discovery.len(),
        new.discovery.len()
    );
    Ok(())
}

fn compare(dir: &Output, old: &transfer::Measurement, new: &transfer::Measurement) -> Result<()> {
    let mut changes = String::from("family\tarm\tchange\tstatus\tkey\n");
    let mut comparison =
        String::from("family\tarm\tmatched_attempts\tbaseline_checked\textended_checked\n");
    for ((family, a, b), (other, c, d)) in old.results.iter().zip(&new.results) {
        assert_eq!(family, other);
        for (name, x, y) in [("learned", a, c), ("control", b, d)] {
            let n = x.outcomes.len().min(y.outcomes.len());
            let keys = |s: &transfer::Score| {
                s.outcomes[..n]
                    .iter()
                    .map(|r| r.0.clone())
                    .collect::<std::collections::BTreeSet<_>>()
            };
            for (change, rows, other) in [("added", y, keys(x)), ("removed", x, keys(y))] {
                for (key, status) in &rows.outcomes[..n] {
                    if !other.contains(key) {
                        writeln!(changes, "{family}\t{name}\t{change}\t{status}\t{key}")?;
                    }
                }
            }
            let count =
                |s: &transfer::Score| s.outcomes[..n].iter().filter(|r| r.1 == "checked").count();
            writeln!(
                comparison,
                "{family}\t{name}\t{n}\t{}\t{}",
                count(x),
                count(y)
            )?;
        }
    }
    dir.write("comparison.tsv", &comparison)?;
    dir.write("predictions.tsv", &changes)?;
    let mut delta = String::from("change\ttemplate\n");
    for name in new.discovery.difference(&old.discovery) {
        writeln!(delta, "added\t{name}")?;
    }
    for name in old.discovery.difference(&new.discovery) {
        writeln!(delta, "lost\t{name}")?;
    }
    dir.write("changes.tsv", &delta)?;
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [src, dest] => run(Path::new(src), Path::new(dest), false),
        [flag, src, dest] if flag == "--replay" => run(Path::new(src), Path::new(dest), true),
        _ => Err("usage: experiment05 [--replay] RUN04 RUN05".into()),
    }
}
