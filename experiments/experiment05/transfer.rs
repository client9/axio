use super::{
    archive::{fingerprint, Store, Trial},
    input::Input,
    language::{Language, Screen},
    pattern::{self, Library},
    search,
    syntax::Equation,
    Output, Result,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

const LIMIT: usize = 128;

fn shuffle(xs: &mut [usize], mut seed: u64) {
    for i in (1..xs.len()).rev() {
        seed = seed.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = seed;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^= z >> 31;
        xs.swap(i, (z % (i as u64 + 1)) as usize);
    }
}

#[derive(Default)]
struct Pool {
    instances: BTreeMap<String, Equation>,
    duplicates: usize,
    raw: usize,
    recreations: usize,
}

// Reserve the entire prospective auxiliary grammar, including failures.
// The exclusion cannot change after inspecting either proof search.
pub fn auxiliary_shape(eq: &Equation) -> bool {
    let mask = |t: &super::syntax::Term| (0..3).filter(|i| t.uses(*i)).collect::<Vec<_>>();
    let vars = mask(&eq.0);
    eq.0.size() <= 4
        && eq.1.size() <= 4
        && !vars.is_empty()
        && vars.len() <= 2
        && vars == mask(&eq.1)
}

fn pool(
    dir: &Output,
    library: &Library,
    ops: &[usize],
    excluded: &BTreeSet<String>,
    control: bool,
) -> Result<Pool> {
    let mut result = Pool::default();
    let mut log = String::from("source\ttemplate\trecreates\tbindings\tkey\tstatus\n");
    for (name, learned) in &library.patterns {
        let randomized;
        let pat = if control {
            let mut vars = learned.variables();
            shuffle(&mut vars, fingerprint(name.as_bytes()));
            randomized = learned.reassign(&vars);
            &randomized
        } else {
            learned
        };
        let template = pat.canonical();
        let recreates = library.patterns.contains_key(&template);
        result.recreations += usize::from(recreates);
        for mut n in 0..ops.len().pow(pat.holes as u32) {
            let mut args = vec![];
            for _ in 0..pat.holes {
                args.push(ops[n % ops.len()]);
                n /= ops.len();
            }
            let eq = pat.fill(&args);
            let key = pattern::key(&eq);
            result.raw += 1;
            let status = if eq.0 == eq.1 {
                "reflexive"
            } else if excluded.contains(&key) {
                "original_queue"
            } else if auxiliary_shape(&eq) {
                "auxiliary_space"
            } else if result.instances.contains_key(&key) {
                result.duplicates += 1;
                "duplicate"
            } else {
                result.instances.insert(key.clone(), eq);
                "eligible"
            };
            writeln!(
                log,
                "{name}\t{template}\t{recreates}\t{args:?}\t{key}\t{status}"
            )?;
        }
    }
    dir.write("instances.tsv", &log)?;
    Ok(result)
}

#[derive(Default)]
pub struct Score {
    pub outcomes: Vec<(String, &'static str)>,
    pub checked: usize,
    pub refuted: usize,
    pub unknown: usize,
    pub exhausted: usize,
    pub cost: usize,
}

fn evaluate(
    dir: &Output,
    input: &Input,
    lang: &mut Language,
    pool: Pool,
    n: usize,
) -> Result<Score> {
    let mut trial = Trial::new(dir.clone(), Store::new(&input.defs))?;
    let mut log = String::from("goal\tkey\tstatus\twitness_or_error\tlhs\trhs\n");
    let mut ranked: Vec<_> = pool.instances.into_iter().collect();
    ranked.sort_by_key(|(k, _)| fingerprint(k.as_bytes()));
    let mut s = Score::default();
    for (i, (k, eq)) in ranked.iter().take(n).enumerate() {
        let (status, evidence) = match lang.screen(eq)? {
            Screen::Unknown(e) => {
                s.unknown += 1;
                ("unknown", e)
            }
            Screen::Refuted(e) => {
                s.refuted += 1;
                ("refuted", e)
            }
            Screen::Survived => {
                let checked = trial.attempt(input, lang, "transfer", i, eq, search::PER_GOAL)?;
                if checked {
                    s.checked += 1;
                    ("checked", String::new())
                } else {
                    s.exhausted += 1;
                    ("exhausted", String::new())
                }
            }
        };
        s.outcomes.push((k.clone(), status));
        writeln!(log, "{i}\t{k}\t{status}\t{evidence}\t{}\t{}", eq.0, eq.1)?;
    }
    s.cost = trial.spent;
    trial.finish()?;
    dir.write("outcomes.tsv", &log)?;
    Ok(s)
}

pub struct Measurement {
    pub discovery: BTreeSet<String>,
    pub results: Vec<(usize, Score, Score)>,
}

pub fn measure(
    dir: &Output,
    input: &Input,
    lang: &mut Language,
    store: &Store,
) -> Result<Measurement> {
    let excluded = input
        .goals
        .iter()
        .map(|g| pattern::key(&g.equation))
        .collect();
    let discovery = pattern::extract(&dir.sub("all")?, store, lang, None)?;
    let mut summary=String::from("family\ttraining\ttemplates\tarm\trecreated\traw\tduplicates\tdistinct\tattempts\tchecked\trefuted\tunknown\texhausted\texpansions\n");
    let mut results = vec![];
    for family in lang.family.values().copied().collect::<BTreeSet<_>>() {
        let fold = dir.sub(&format!("hold-{family}"))?;
        let library = pattern::extract(&fold, store, lang, Some(family))?;
        let ops: Vec<_> = lang
            .selected
            .iter()
            .copied()
            .filter(|f| lang.family[f] == family)
            .collect();
        let learned = fold.sub("learned")?;
        let control = fold.sub("control")?;
        let a = pool(&learned, &library, &ops, &excluded, false)?;
        let b = pool(&control, &library, &ops, &excluded, true)?;
        let n = LIMIT.min(a.instances.len()).min(b.instances.len());
        let mut score = |name: &str, path: &Output, p: Pool| -> Result<Score> {
            let before = format!(
                "{}\t{}\t{}\t{}",
                p.recreations,
                p.raw,
                p.duplicates,
                p.instances.len()
            );
            let s = evaluate(path, input, lang, p, n)?;
            writeln!(
                summary,
                "{family}\t{}\t{}\t{name}\t{before}\t{n}\t{}\t{}\t{}\t{}\t{}",
                library.training,
                library.patterns.len(),
                s.checked,
                s.refuted,
                s.unknown,
                s.exhausted,
                s.cost
            )?;
            Ok(s)
        };
        results.push((
            family,
            score("learned", &learned, a)?,
            score("control", &control, b)?,
        ));
    }
    dir.write("summary.tsv", &summary)?;
    dir.write("COMPLETE", "")?;
    Ok(Measurement {
        discovery: discovery.patterns.into_keys().collect(),
        results,
    })
}
