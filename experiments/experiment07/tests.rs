use super::*;
use crate::search::{self as engine, arena, copy, outputs, search, uses_all_inputs, Reach};
use climb::SplitMix;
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
    let outs = engine::observe(&found, s.grid, s.fuel);
    let plain = climb::behaviors(&found, &outs, &s);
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

/// Addition in an otherwise empty library.
fn addition() -> (axio::Arena, axio::FuncId) {
    let first = search(&arena(), &[], 48).unwrap();
    let add = first
        .emitted
        .iter()
        .find(|(f, _)| first.arena.render(*f) == "(rec 2 $0 (s $2))");
    let mut a = arena();
    let f = copy(&first.arena, &mut a, add.unwrap().0).unwrap();
    (a, f)
}

#[test]
fn laws_are_proved_separate_and_replayable() {
    let s = tiny();
    let (mut a, f) = addition();
    let l = laws::laws(&mut a, f, &[], &s).unwrap();
    let texts: Vec<_> = l
        .checked
        .iter()
        .map(|t| format!("{} = {}", t.equation.0, t.equation.1))
        .collect();
    assert!(texts.contains(&"$0 = (f0 0 $0)".to_string()), "{texts:?}");
    assert!(texts.contains(&"(f0 $0 $1) = (f0 $1 $0)".to_string()));
    assert!(!texts.contains(&"$0 = (f0 $0 0)".to_string())); // the definition itself
    assert!(l.separate > 1 && l.separate < l.checked.len());
    assert!(l.expansions <= s.law_expansions);
    // Known theorems are checked again before use, and a false one is refused.
    assert!(laws::laws(&mut a, f, &l.checked, &s).is_ok());
    let mut bad = l.checked.clone();
    bad[0].equation.1 = syntax::Term::zero();
    assert!(laws::laws(&mut a, f, &bad, &s).is_err());
    let [(_, words), (_, table), (_, proofs)] = laws::archive(&a, &l.checked);
    assert_eq!(
        laws::replay(&words, &table, &proofs).unwrap(),
        l.checked.len()
    );
    let forged = table.replacen("(f0 $1 $0)", "(f0 $1 $1)", 1);
    assert_ne!(forged, table);
    assert!(laws::replay(&words, &forged, &proofs).is_err());
}

#[test]
fn a_general_law_covers_its_instances() {
    let (a, _) = addition();
    let defs = laws::definitions(&a);
    let theorem = |l: &str, r: &str| {
        let side = |t| syntax::parse(t, &defs, syntax::WIDTH).unwrap();
        let equation = syntax::Equation(side(l), side(r));
        laws::Theorem {
            equation,
            induction: None,
            body: String::new(),
        }
    };
    let general = theorem("(f0 $0 $1)", "(f0 $1 $0)");
    let special = theorem("(f0 0 $0)", "(f0 $0 0)");
    let swapped = theorem("(f0 (s $0) 0)", "(f0 0 (s $0))");
    let other = theorem("$0", "(f0 0 $0)");
    assert_eq!(
        laws::separate(&[special.clone(), general, swapped, other]),
        2
    );
    assert_eq!(laws::separate(&[special]), 1);
}

#[test]
fn ranking_medians_and_answers() {
    assert_eq!(climb::best(&[1, 5, 5, 7], 2), [3, 1]);
    assert_eq!(climb::best(&[0, 0, 0], 2), [0, 1]); // cheapest: every score ties
    assert_eq!(median(&[3, 0, 1, 1]), 2);
    let laws = |landmarks, stall| Outcome {
        name: "laws".into(),
        landmarks,
        basic: 0,
        stall,
    };
    let answers = |o: &Outcome, plain, random: &[usize]| -> Vec<bool> {
        decide(o, plain, random, 19)
            .into_iter()
            .map(|a| a.1)
            .collect()
    };
    let mut random = vec![2; 19];
    random.push(9);
    assert_eq!(answers(&laws(3, None), 2, &random), [true, true, true]);
    random[0] = 3; // a tie counts against
    assert_eq!(
        answers(&laws(3, Some(4)), 3, &random),
        [false, false, false]
    );
}

#[test]
fn each_rule_keeps_what_it_should() {
    let s = tiny();
    let none = HashSet::new();
    let kept = |rule| {
        let c = climb(&rule, &none, &s).unwrap();
        let first: Vec<_> = c
            .kept
            .iter()
            .filter(|k| k.round == 1)
            .map(|k| k.definition.clone())
            .collect();
        (first, c)
    };
    let (cheapest, c) = kept(Rule::Cheapest);
    let fresh: Vec<_> = c.rounds[0].fresh[..2]
        .iter()
        .map(|&i| {
            c.rounds[0]
                .found
                .arena
                .render(c.rounds[0].found.emitted[i].0)
        })
        .collect();
    assert_eq!(cheapest, fresh);
    let (_, c) = kept(Rule::Variety);
    let distinct = |o: &Vec<u64>| o.iter().collect::<HashSet<_>>().len();
    let list = c.rounds[0].fresh.iter().take(s.shortlist);
    let most = list
        .map(|&i| distinct(c.rounds[0].outputs[i].as_ref().unwrap()))
        .max();
    assert_eq!(Some(distinct(&c.kept[0].outputs)), most);
    assert_eq!(c.kept[0].score, most);
    // Experiment 02 found predecessor to be the most used callee.
    assert_eq!(kept(Rule::Usage).0[0], "(rec 1 0 $0)");
}

#[test]
fn a_small_experiment_completes_repeats_and_replays() {
    let changes = [
        "definitions_per_round=300",
        "rounds=3",
        "shortlist=6",
        "random_arms=2",
        "law_term_size=4",
        "law_expansions=300",
        "law_expansions_per_goal=60",
    ];
    let s = Settings::parse(PLAN, &changes).unwrap();
    let root = std::env::temp_dir().join(format!("axio-07-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir(&root).unwrap();
    let (a, b) = (root.join("a"), root.join("b"));
    assert_eq!(experiment(&s, &a).unwrap(), experiment(&s, &b).unwrap());
    let mut files = 0;
    for dir in fs::read_dir(&a).unwrap() {
        let dir = dir.unwrap().path();
        let list = if dir.is_dir() {
            fs::read_dir(&dir)
                .unwrap()
                .map(|f| f.unwrap().path())
                .collect()
        } else {
            vec![dir]
        };
        for f in list {
            let twin = b.join(f.strip_prefix(&a).unwrap());
            assert_eq!(fs::read(&f).unwrap(), fs::read(twin).unwrap(), "{f:?}");
            files += 1;
        }
    }
    assert!(files > 40);
    assert!(replay(&a).unwrap() > 0);
    let text = fs::read_to_string(a.join("laws/scored.tsv")).unwrap();
    assert_eq!(text.lines().count(), 1 + 2 * 6); // two choosing rounds of six
    assert!(experiment(&s, &a).is_err()); // never overwrites a run
    fs::remove_file(a.join("COMPLETE")).unwrap();
    assert!(replay(&a).is_err());
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_follow_up_repeats_the_same_round_with_more_budget() {
    let s = tiny();
    let c = climb(&Rule::Random(5), &HashSet::new(), &s).unwrap();
    let same = Settings {
        follow_up: 1,
        ..s.clone()
    };
    let r = c.again(2, &HashSet::new(), &same).unwrap();
    assert_eq!(
        (r.fresh.clone(), r.ground),
        (c.rounds[1].fresh.clone(), c.rounds[1].ground)
    );
    let more = c.again(2, &HashSet::new(), &s).unwrap();
    assert_eq!(more.found.emitted.len(), s.follow_up * s.budget);
}
