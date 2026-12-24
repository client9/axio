use super::*;
use axio::EvalError::FuelExhausted;
use search::canonical;
use std::collections::HashSet;

#[test]
fn grammar_and_reuse() -> Result<()> {
    for (pilot, expected) in [(true, [4, 4, 20, 52, 228]), (false, [4, 4, 132, 388, 8964])] {
        let lang = Language::new(pilot)?;
        let mut counts = [0; 5];
        let mut seen = HashSet::new();
        for (id, t) in lang.terms.iter().enumerate() {
            counts[t.size - 1] += 1;
            assert!(seen.insert(t.expr));
            assert_eq!(t.renamed[0], id);
            assert!(t.variables <= 7);
            assert_eq!(t.size, t.text.split_whitespace().count());
        }
        assert_eq!(counts, expected);
        assert_eq!(
            lang.terms.iter().map(|t| t.uses).sum::<usize>(),
            lang.terms.iter().map(|t| t.size).sum::<usize>()
        );
        let f = lang.vocabulary[0];
        assert_eq!(lang.arena.cost(f), 4);
        assert_eq!(
            lang.terms
                .iter()
                .find(|t| t.text == format!("(f{} $0 $0)", f.index()))
                .unwrap()
                .size,
            3
        );
    }
    Ok(())
}

#[test]
fn pilot_pairs_equal_explicit_enumeration() -> Result<()> {
    let lang = Language::new(true)?;
    let s = Samples::new(&lang, FUEL);
    let p = Partition::new(&s, false);
    let mut explicit = vec![];
    for i in 0..s.values.len() {
        for j in i + 1..s.values.len() {
            if s.values[i] == s.values[j] {
                explicit.push((i, j));
            }
        }
    }
    assert_eq!(explicit, p.pairs().collect::<Vec<_>>());
    assert_eq!(p.count(), 1230);
    let pool = search::candidates(&lang.terms, &s, &p);
    assert_eq!(pool.len(), 331);
    assert_eq!(
        pool.iter().map(|c| c.multiplicity).sum::<usize>(),
        p.count()
    );
    let ranks = search::rank(&pool);
    let mut validation = Validation::new(&lang, &s);
    for c in &pool {
        assert_eq!(validation.check(c.key), Outcome::Survived);
    }
    for (r, repeated) in ranks.iter().zip(search::rank(&pool)) {
        assert_eq!(r.order, repeated.order);
        assert_eq!(r.order.iter().collect::<HashSet<_>>().len(), pool.len());
    }
    Ok(())
}

#[test]
fn renaming_preserves_equations_and_counterexamples() -> Result<()> {
    let lang = Language::new(false)?;
    let terms = &lang.terms;
    let find = |text: &str| terms.iter().position(|t| t.text == text).unwrap();
    let a = find("(f39 $0 $1)");
    let b = find("(f39 $1 $0)");
    let key = canonical(terms, (a, b));
    assert_ne!(key, canonical(terms, (a, a)));
    assert_ne!(key.0, key.1);
    for p in 0..6 {
        assert_eq!(
            key,
            canonical(terms, (terms[b].renamed[p], terms[a].renamed[p]))
        );
    }
    let s = Samples::new(&lang, FUEL);
    let small = Partition::new(&s, true);
    let medium = Partition::new(&s, false);
    assert_eq!((small.count(), medium.count()), (1_021_101, 608_085));
    let x = find("$0");
    let square = find("(f292 $0 $0)");
    assert_eq!(small.membership[square], small.membership[x]);
    assert_ne!(medium.membership[square], medium.membership[x]);
    assert_eq!(
        compare(&s.cube, &s.values[square], &s.values[x]),
        Outcome::Refuted([2, 0, 0], 4, 2)
    );
    let mut validation = Validation::new(&lang, &s);
    assert_eq!(validation.check((a, b)), Outcome::Survived);
    assert_eq!(
        validation.check((x, find("(f324 $0 (f324 0 $0))"))),
        Outcome::Refuted([3, 0, 0], 3, 6)
    );
    Ok(())
}

#[test]
fn resource_limits_are_not_counterexamples() -> Result<()> {
    let lang = Language::new(true)?;
    let s = Samples::new(&lang, 1);
    let p = Partition::new(&s, true);
    for (id, t) in lang.terms.iter().enumerate() {
        assert_eq!(p.membership[id].is_some(), t.size == 1);
        assert_eq!(t.text, lang.arena.expression_text(t.expr));
    }
    let inputs = [[0, 0, 0], [1, 0, 0]];
    let failed = [Err(FuelExhausted), Ok(1)];
    assert_eq!(
        compare(&inputs, &failed, &[Ok(0), Ok(1)]),
        Outcome::Unresolved(inputs[0], failed[0], Ok(0))
    );
    assert_eq!(
        compare(&inputs, &failed, &[Ok(0), Ok(2)]),
        Outcome::Refuted(inputs[1], 1, 2)
    );
    Ok(())
}
