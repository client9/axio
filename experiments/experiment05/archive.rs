//! Check every imported and newly accepted proof. Carry transitive support
//! from proof terms, instantiated lemma arguments and defining bodies.
use super::{
    checker::Book,
    input::Input,
    language::Language,
    search::{self, Arm},
    syntax::{Definition, Equation},
    Output, Result,
};
use std::collections::{BTreeSet, VecDeque};
use std::fmt::Write;
use std::fs;
use std::path::Path;

pub const FROZEN: &str = include_str!("frozen-04.tsv");

pub fn fingerprint(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325u64, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x100000001b3)
    })
}

pub fn verify(root: &Path) -> Result<()> {
    for line in FROZEN.lines().skip(1) {
        let (name, expected) = line.split_once('\t').unwrap();
        if fingerprint(&fs::read(root.join(name))?) != u64::from_str_radix(expected, 16)? {
            return Err(format!("changed Experiment 04 file: {name}").into());
        }
    }
    Ok(())
}

pub struct Entry {
    pub candidate: Option<usize>,
    pub operations: BTreeSet<usize>,
}

impl Entry {
    pub fn trainable(&self, lang: &Language, held: Option<usize>) -> bool {
        self.candidate.is_some()
            && !held.is_some_and(|h| {
                self.operations
                    .iter()
                    .any(|f| lang.family.get(f) == Some(&h))
            })
    }
}

pub struct Store<'a> {
    pub book: Book<'a>,
    pub entries: Vec<Entry>,
}

pub fn variable(i: &str) -> Result<Option<usize>> {
    if i == "-" {
        Ok(None)
    } else {
        Ok(Some(i.parse()?))
    }
}

impl<'a> Store<'a> {
    pub fn new(defs: &'a [Definition]) -> Self {
        Self {
            book: Book::new(defs),
            entries: vec![],
        }
    }

    fn accept(
        &mut self,
        lang: &Language,
        candidate: Option<usize>,
        eq: &Equation,
        induction: Option<usize>,
        body: &str,
    ) -> Result<super::checker::Checked> {
        let checked = self.book.check(eq, induction, body)?;
        let mut operations = BTreeSet::new();
        for &dep in &checked.dependencies {
            operations.extend(&self.entries[dep].operations);
        }
        // Every call in a parsed term has canonical spelling "(fN ...)".
        // Include even an unused argument of a lemma instantiation.
        for text in [body, checked.trace.as_str()] {
            for arg in text.split("(f").skip(1) {
                let (n, _) = arg.split_once(' ').ok_or("bad proof call")?;
                operations.extend(lang.closure(n.parse()?));
            }
        }
        self.entries.push(Entry {
            candidate,
            operations,
        });
        Ok(checked)
    }

    pub fn baseline(root: &Path, input: &'a Input, lang: &Language) -> Result<Self> {
        let mut store = Self::new(&input.defs);
        let files = root.join("main/reuse");
        let text = fs::read_to_string(files.join("certificates.txt"))?;
        let mut edges = String::from("theorem\tuses\n");
        let mut candidates = BTreeSet::new();
        for (id, block) in text.split_terminator("\n\n").enumerate() {
            let (header, body) = block.split_once('\n').ok_or("missing certificate body")?;
            let fields: Vec<_> = header.split('\t').collect();
            let ["04-v1", src, "reuse", n, c, v] = fields.as_slice() else {
                return Err("bad certificate header".into());
            };
            let c = c.parse::<usize>()?;
            if *src != input.source || n.parse::<usize>()? != id || !candidates.insert(c) {
                return Err("wrong certificate identity".into());
            }
            let goal = input
                .goals
                .iter()
                .find(|g| g.candidate == c)
                .ok_or("missing source goal")?;
            let checked = store.accept(lang, Some(c), &goal.equation, variable(v)?, body)?;
            for dep in checked.dependencies {
                writeln!(edges, "{id}\t{dep}")?;
            }
        }
        if edges != fs::read_to_string(files.join("dependencies.tsv"))?
            || store.entries.len() != 1117
        {
            return Err("unexpected baseline graph".into());
        }
        Ok(store)
    }
}

// A trial either searches or consumes serialized evidence in the same order.
// Replay regenerates the full logs and compares every byte, including headers.
pub struct Trial<'a> {
    dir: Output,
    pub store: Store<'a>,
    pub spent: usize,
    attempts: String,
    proofs: String,
    trace: String,
    edges: String,
    saved: Option<VecDeque<String>>,
    blocks: VecDeque<String>,
}

impl<'a> Trial<'a> {
    pub fn new(dir: Output, store: Store<'a>) -> Result<Self> {
        let mut saved = None;
        let mut blocks = VecDeque::new();
        if dir.replay {
            saved = Some(
                fs::read_to_string(dir.path.join("attempts.tsv"))?
                    .lines()
                    .skip(1)
                    .map(String::from)
                    .collect(),
            );
            blocks = fs::read_to_string(dir.path.join("certificates.txt"))?
                .split_terminator("\n\n")
                .map(String::from)
                .collect();
        }
        Ok(Self {
            dir,
            store,
            spent: 0,
            saved,
            blocks,
            attempts: "phase\tgoal\texpansions\tstatus\ttheorem\tnodes\tlhs\trhs\n".into(),
            proofs: String::new(),
            trace: "theorem\tnode\tcontext\trule\tlhs\trhs\n".into(),
            edges: "theorem\tuses\n".into(),
        })
    }

    pub fn attempt(
        &mut self,
        input: &Input,
        lang: &Language,
        phase: &str,
        goal: usize,
        eq: &Equation,
        limit: usize,
    ) -> Result<bool> {
        let transfer = phase == "transfer";
        let id = self.store.entries.len();
        let mut left = limit;
        let proof = if let Some(log) = &mut self.saved {
            let line = log.pop_front().ok_or("missing attempt")?;
            let fields: Vec<_> = line.split('\t').collect();
            let [_, _, cost, status, _, _, _, _] = fields.as_slice() else {
                return Err("malformed attempt".into());
            };
            left = left
                .checked_sub(cost.parse()?)
                .ok_or("expansion budget exceeded")?;
            if *status == "checked" {
                let block = self.blocks.pop_front().ok_or("missing proof")?;
                let (header, body) = block.split_once('\n').ok_or("missing body")?;
                Some((
                    variable(header.rsplit('\t').next().unwrap())?,
                    format!("{body}\n"),
                ))
            } else {
                None
            }
        } else if limit == 0 {
            None
        } else {
            let arm = if transfer { Arm::Induction } else { Arm::Reuse };
            search::search(&input.defs, eq, arm, self.store.book.theorems(), &mut left)
                .map(|p| (p.induction, p.body))
        };
        let cost = limit - left;
        if (limit > 0 || proof.is_some()) && cost == 0 {
            return Err("empty proof attempt".into());
        }
        self.spent += cost;
        write!(self.attempts, "{phase}\t{goal}\t{cost}\t")?;
        let result = if let Some((i, body)) = proof {
            let checked =
                self.store
                    .accept(lang, (phase == "retry").then_some(goal), eq, i, &body)?;
            if transfer && !checked.dependencies.is_empty() {
                return Err("lemma used during isolated transfer".into());
            }
            for d in checked.dependencies {
                writeln!(self.edges, "{id}\t{d}")?;
            }
            for line in checked.trace.lines() {
                writeln!(self.trace, "{id}\t{line}")?;
            }
            let var = i.map_or("-".into(), |n| n.to_string());
            writeln!(
                self.proofs,
                "05-v1\t{}\t{phase}\t{id}\t{goal}\t{var}\n{body}",
                input.source
            )?;
            write!(self.attempts, "checked\t{id}\t{}", checked.nodes)?;
            true
        } else {
            let status = if limit == 0 {
                "unattempted"
            } else {
                "exhausted"
            };
            write!(self.attempts, "{status}\t\t0")?;
            false
        };
        writeln!(self.attempts, "\t{}\t{}", eq.0, eq.1)?;
        Ok(result)
    }

    pub fn finish(self) -> Result<Store<'a>> {
        self.dir.write("attempts.tsv", &self.attempts)?;
        self.dir.write("certificates.txt", &self.proofs)?;
        self.dir.write("trace.tsv", &self.trace)?;
        self.dir.write("dependencies.tsv", &self.edges)?;
        Ok(self.store)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::syntax::{definitions, parse, Term};

    #[test]
    fn holdout_follows_definitions_and_indirect_proof_dependencies() {
        let defs = definitions(
            "function\tselected\tdefinition
0\ttrue\t(def 2 $0)
1\ttrue\t(def 2 $1)
2\ttrue\t(def 2 0)
3\ttrue\t(def 2 (s (f0 $0 $1)))",
        )
        .unwrap();
        let lang = Language::new(&defs).unwrap();
        assert_eq!(lang.family[&0], lang.family[&1]);
        assert_ne!(lang.family[&0], lang.family[&3]);
        assert!(lang.closure(3).contains(&0));
        let x = Term::var(0);
        let first = Equation(parse("(f0 $0 $1)", &defs, 3).unwrap(), x.clone());
        let eq = Equation(x.clone(), x);
        let mut store = Store::new(&defs);
        store
            .accept(&lang, Some(0), &first, None, "root\tunfold\t(f0 $0 $1)")
            .unwrap();
        store
            .accept(
                &lang,
                None,
                &eq,
                None,
                "root\tlemma\t0\tlr\t$0\t$1\t0\nroot\tsym\t0\nroot\ttrans\t1\t0",
            )
            .unwrap();
        store
            .accept(&lang, Some(4), &eq, None, "root\tlemma\t1\tlr\t$0\t0\t0")
            .unwrap();
        assert!(!store.entries[1].trainable(&lang, None));
        assert!(!store.entries[2].trainable(&lang, Some(lang.family[&1])));
        assert!(store.entries[2].trainable(&lang, Some(lang.family[&2])));
    }
}
