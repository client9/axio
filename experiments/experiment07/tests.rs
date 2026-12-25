use super::*;
use climb::SplitMix;
use search::{arena, copy, outputs, search, uses_all_inputs, Reach};
use std::collections::HashSet;

fn tiny() -> Settings {
    Settings::parse(PLAN, &["definitions_per_round=1135", "rounds=3"]).unwrap()
}

#[test]
fn without_kept_functions_the_search_matches_the_original() {
    let old = axio::enumerate(8, 2, 1_000_000).unwrap();
    let new = search(&arena(), &[], 4_556).unwrap();
    assert_eq!(new.emitted.len(), old.ids().len());
    for (id, &(f, cost)) in old.ids().zip(&new.emitted) {
        assert_eq!((id, old.cost(id)), (f, cost));
        assert_eq!(old.render(id), new.arena.render(f));
    }
    assert_eq!(new.complete, 8);
    assert_eq!(search(&arena(), &[], 4_555).unwrap().complete, 7);
}

#[test]
fn a_kept_function_is_cheap_and_appears_once() {
    let first = search(&arena(), &[], 48).unwrap();
    let mut library = arena();
    let add = first
        .emitted
        .iter()
        .find(|(f, _)| first.arena.render(*f) == "(rec 2 $0 (s $2))");
    let add = copy(&first.arena, &mut library, add.unwrap().0).unwrap();
    let next = search(&library, &[add], 5_000).unwrap();
    let text = format!("(rec 2 0 (f{} $0 $2))", next.kept[0].index());
    let hit = next
        .emitted
        .iter()
        .find(|(f, _)| next.arena.render(*f) == text)
        .unwrap();
    assert_eq!(hit.1, 6); // as in Experiment 02
    assert_eq!(
        outputs(&next.arena, hit.0, 2, 1_000).unwrap(),
        [0, 0, 0, 0, 1, 2, 0, 2, 4]
    );
    let ids: HashSet<_> = next.emitted.iter().map(|x| x.0).collect();
    assert_eq!(ids.len(), next.emitted.len());
    let mut reach = Reach::new(&next.arena, &next.kept);
    assert!(reach.calls(hit.0) && !reach.calls(next.kept[0]));
}

#[test]
fn inputs_and_references() {
    assert!(uses_all_inputs(&[0, 1, 1, 2], 2, 1));
    assert!(!uses_all_inputs(&[0, 1, 0, 1], 2, 1) && !uses_all_inputs(&[0, 0, 1, 1], 2, 1));
    assert!(!uses_all_inputs(&[3, 3], 1, 1));
    let get = |name| PANEL.iter().find(|p| p.name == name).unwrap();
    let grid = |f: &dyn Fn(u64, u64) -> u64| -> Vec<u64> {
        (0..=5)
            .flat_map(|x| (0..=5).map(move |y| (x, y)))
            .map(|(x, y)| f(x, y))
            .collect()
    };
    let less = get("less_than");
    assert!(less.fits(&grid(&|x, y| u64::from(x < y)), 2, 5));
    assert!(less.fits(&grid(&|x, y| u64::from(x >= y)), 2, 5)); // other truth convention
    assert!(less.fits(&grid(&|x, y| u64::from(y < x)), 2, 5)); // other argument order
    assert!(!less.fits(&grid(&|x, y| u64::from(x == y)), 2, 5));
    let rem = get("remainder");
    assert!(rem.fits(&grid(&|x, y| if y == 0 { 7 } else { x % y }), 2, 5));
    assert!(!rem.fits(&grid(&|x, y| x.saturating_sub(y)), 2, 5));
    let value = |name, x, y| (get(name).rule)(x, y).unwrap();
    assert_eq!(
        (
            value("binomial", 5, 2),
            value("binomial", 2, 5),
            value("binomial", 0, 0)
        ),
        (10, 0, 1)
    );
    assert_eq!(
        (value("fibonacci", 8, 0), value("integer_square_root", 8, 0)),
        (21, 2)
    );
    assert_eq!(
        (
            value("greatest_common_divisor", 6, 4),
            value("cantor_pairing", 1, 2)
        ),
        (2, 8)
    );
    let primes: Vec<_> = (0..=8).filter(|&x| value("primality", x, 0) == 1).collect();
    assert_eq!(primes, [2, 3, 5, 7]);
    assert_eq!(PANEL.iter().filter(|p| p.is_landmark()).count(), 15);
    assert_eq!(PANEL.iter().filter(|p| p.group == Group::Basic).count(), 13);
    assert!(HAND.iter().all(|n| PANEL.iter().any(|p| p.name == *n)));
}

#[test]
fn the_loop_repeats_exactly_and_never_keeps_an_old_behavior() {
    let s = tiny();
    let none = HashSet::new();
    let key = |c: &Climb| -> Vec<_> {
        c.kept
            .iter()
            .map(|k| (k.round, k.definition.clone(), k.outputs.clone()))
            .collect()
    };
    let a = climb(&Rule::Random(5), &none, &s).unwrap();
    assert_eq!(key(&a), key(&climb(&Rule::Random(5), &none, &s).unwrap()));
    assert_ne!(key(&a), key(&climb(&Rule::Random(6), &none, &s).unwrap()));
    assert_eq!(a.kept.len(), 4);
    let distinct: HashSet<_> = a.kept.iter().map(|k| &k.outputs).collect();
    assert_eq!(distinct.len(), 4);
    let hand = climb(&Rule::Hand(HAND), &none, &s).unwrap();
    let names: Vec<_> = hand.kept.iter().map(|k| k.note).collect();
    assert_eq!(names[0], "addition");
    // Everything the hand arm reaches in round 1 is in a plain search too.
    let found = search(&arena(), &[], s.budget).unwrap();
    let plain = climb::behaviors(&found, &s);
    assert_eq!(
        climb(&Rule::Hand(HAND), &plain, &s).unwrap().rounds[0].ground,
        0
    );
}

#[test]
fn stalling_needs_two_quiet_rounds_in_a_row() {
    assert_eq!(climb::stall(&[1, 2, 3, 5, 6], 6), None);
    assert_eq!(climb::stall(&[1, 2, 5], 6), Some(3));
    assert_eq!(climb::stall(&[1], 6), Some(2));
    assert_eq!(climb::stall(&[1, 2, 3, 4, 5], 6), None); // one quiet round at the end
    let mut r = SplitMix(0);
    assert_eq!(r.next(), 0xe220_a839_7b1d_cdaf); // published SplitMix64 value
}

#[test]
fn an_accidental_prime_test_is_rejected() {
    let p = PANEL.iter().find(|p| p.name == "primality").unwrap();
    let odd_or_two = |max: u64| -> Vec<u64> {
        (0..=max)
            .map(|x| u64::from(x == 2 || (x > 1 && x % 2 == 1)))
            .collect()
    };
    let checks = tiny().checks;
    assert!(p.fits(&odd_or_two(8), 1, 8)); // agrees until nine
    assert!(!p.fits(&odd_or_two(p.check_max(checks)), 1, p.check_max(checks)));
}
