//! Human labels are applied only after the proof queue is closed.
use super::{
    file,
    search::{canonical, compare, Candidate, Outcome, Ranking, Validation, LIMIT},
    terms::{Language, Samples},
    Result,
};
use std::io::Write;
use std::path::Path;

pub fn report(
    dir: &Path,
    lang: &Language,
    s: &Samples,
    pool: &[Candidate],
    ranks: &[Ranking],
    checked: &[Option<Outcome>],
) -> Result<()> {
    let mut w = file(dir, "discoveries.md")?;
    let t = &lang.terms;
    writeln!(w,"# Equation search\n\n[Terms](terms.tsv) · [Candidates](candidates.tsv) · [Challenges](challenges.tsv) · [Proof queue](proof_queue.tsv) · [Policy scores](policies.tsv)\n")?;
    writeln!(w,"{} terms yielded {} distinct equation keys after the 0–2 challenge. The policies shortlisted {} keys. {} passed the 0–5 grid. These remain conjectures.\n",t.len(),pool.len(),checked.iter().flatten().count(),checked.iter().filter(|r|**r==Some(Outcome::Survived)).count())?;
    writeln!(w,"## First three choices by policy\n\n| Policy | Rank | Equation | Candidate row | Outcome |\n|---|---:|---|---:|---|")?;
    for policy in ranks.iter().take(3) {
        for (i, &id) in policy.order.iter().take(3).enumerate() {
            let (a, b) = pool[id].key;
            writeln!(
                w,
                "| {} | {} | `{} = {}` | [row {}](candidates.tsv#L{}) | {} |",
                policy.policy,
                i + 1,
                t[a].text,
                t[b].text,
                id + 2,
                id + 2,
                checked[id].unwrap().status()
            )?;
        }
    }
    let mut failures = checked
        .iter()
        .enumerate()
        .filter_map(|(id, o)| match o {
            Some(Outcome::Refuted(p, x, y)) => Some((id, p, x, y)),
            _ => None,
        })
        .peekable();
    if failures.peek().is_some() {
        writeln!(w,"\n## Counterexamples on 0–5\n\n| Candidate | Equation | Input | Left | Right |\n|---|---|---|---:|---:|")?;
        for (id, p, x, y) in failures {
            let (a, b) = pool[id].key;
            writeln!(
                w,
                "| [{id}](candidates.tsv#L{}) | `{} = {}` | {p:?} | {x} | {y} |",
                id + 2,
                t[a].text,
                t[b].text
            )?;
        }
    }
    writeln!(w,"\n## Observer checks\n\nThese independent checks do not change the rankings or proof queue. Each ID is local to this run. Rows include the header.\n")?;
    let identify = |text: &str| {
        lang.vocabulary
            .iter()
            .find(|&&f| lang.arena.render(f) == text)
            .map(|f| format!("f{}", f.index()))
    };
    let Some(add) = identify("(rec 2 $0 (s $2))") else {
        return Ok(w.flush()?);
    };
    let mut examples = vec![
        ("Additive identity", format!("({add} $0 0)"), "$0".into()),
        (
            "Addition commutes",
            format!("({add} $0 $1)"),
            format!("({add} $1 $0)"),
        ),
        (
            "Addition associates",
            format!("({add} ({add} $0 $1) $2)"),
            format!("({add} $0 ({add} $1 $2))"),
        ),
    ];
    if let Some(mul) = identify(&format!("(rec 2 0 ({add} $0 $2))")) {
        examples.extend([
            (
                "Multiplicative identity",
                format!("({mul} $0 (s 0))"),
                "$0".into(),
            ),
            ("Zero product", format!("({mul} $0 0)"), "0".into()),
            (
                "Multiplication commutes",
                format!("({mul} $0 $1)"),
                format!("({mul} $1 $0)"),
            ),
            (
                "Multiplication associates",
                format!("({mul} ({mul} $0 $1) $2)"),
                format!("({mul} $0 ({mul} $1 $2))"),
            ),
            ("Square equals input", format!("({mul} $0 $0)"), "$0".into()),
        ]);
    }
    writeln!(w,"| Check | Term IDs | Candidate row | Best policy and rank | Shortlisted | Independent check |\n|---|---|---|---|---|---|")?;
    let mut validation = Validation::new(lang, s);
    for (name, x, y) in examples {
        let find = |text: &str| {
            t.iter()
                .position(|term| term.text == text)
                .ok_or("missing observer term")
        };
        let (a, b) = (find(&x)?, find(&y)?);
        let key = canonical(t, (a, b));
        let small = compare(&s.cube, &s.values[a], &s.values[b]);
        if let Some(id) = pool.iter().position(|c| c.key == key) {
            let (best, policy) = ranks
                .iter()
                .map(|r| {
                    (
                        r.order.iter().position(|&j| j == id).unwrap() + 1,
                        &r.policy,
                    )
                })
                .min()
                .unwrap();
            let listed = if best <= LIMIT { "yes" } else { "no" };
            writeln!(w,"| {name} | {a}, {b} | [row {}](candidates.tsv#L{}) | {policy} {best} | {listed} | {} on 0–5 |",id+2,id+2,validation.check((a,b)).status())?;
        } else {
            writeln!(w, "| {name} | {a}, {b} | — | — | no | {small:?} |")?;
        }
    }
    writeln!(w,"\nDistributivity needs a seven-node side. It is outside this run. See [the vocabulary](vocabulary.tsv) for available functions.")?;
    w.flush()?;
    Ok(())
}
