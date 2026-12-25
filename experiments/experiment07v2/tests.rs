use super::*;
use climb::{ranked, swapped, trial, Candidate, Count, SplitMix};
use search::{arena, copy, outputs, search};
use std::collections::HashSet;

fn tiny(more: &[&str]) -> Settings {
    let mut changes = vec![
        "definitions_per_round=1135",
        "rounds=3",
        "candidates=8",
        "second_pick_candidates=4",
    ];
    changes.extend(more);
    Settings::parse(PLAN, &changes).unwrap()
}

/// Definitions from a plain search, by their text, in one store.
fn store(texts: &[&str]) -> (axio::Arena, Vec<Candidate>) {
    let found = search(&arena(), &[], 1135).unwrap();
    let mut a = arena();
    let one = |text: &&str| {
        let hit = found
            .emitted
            .iter()
            .find(|(f, _)| found.arena.render(*f) == **text);
        let &(f, cost) = hit.unwrap();
        let id = copy(&found.arena, &mut a, f).unwrap();
        Candidate {
            outputs: outputs(&a, id, 5, 100_000).unwrap(),
            cost,
            id,
        }
    };
    let all = texts.iter().map(one).collect();
    (a, all)
}

fn grid(f: impl Fn(u64, u64) -> u64) -> Vec<u64> {
    (0..=5)
        .flat_map(|x| (0..=5).map(move |y| (x, y)))
        .map(|(x, y)| f(x, y))
        .collect()
}

#[test]
fn breeding_variations_loses_to_shortening_several_targets() {
    let s = tiny(&[]);
    // Addition, and x + 2y, which mostly leads to more of its own kind.
    let (a, c) = store(&["(rec 2 $0 (s $2))", "(rec 2 $0 (s (s $2)))"]);
    let goals = [
        grid(|x, y| x * y),
        grid(|x, y| x + y + x),
        grid(|x, y| x * y + x),
    ];
    let targets: HashSet<_> = goals.iter().collect();
    let score = |i: usize| trial(&a, &[], &c[i], 4000, &Count::Targets(&targets), &s).unwrap();
    assert_eq!(score(0), 3);
    assert!(score(1) < score(0));
    // Both still reach many functions outside the list of targets.
    let none = HashSet::new();
    let any = |i: usize| trial(&a, &[], &c[i], 4000, &Count::Unseen(&none), &s).unwrap();
    assert!(any(1) > 50 && any(0) > 50);
}

#[test]
fn a_candidate_earns_nothing_for_itself_or_its_swap() {
    let s = tiny(&[]);
    let (a, c) = store(&["(rec 2 $0 (s (s $2)))"]);
    let own = grid(|x, y| x + 2 * y);
    let other = grid(|x, y| y + 2 * x);
    assert_eq!(c[0].outputs, own);
    assert_eq!(swapped(&own, 5), other);
    assert_eq!(swapped(&[1, 2, 3, 4, 5, 6], 5), [1, 2, 3, 4, 5, 6]);
    let targets: HashSet<_> = [&own, &other].into();
    assert_eq!(
        trial(&a, &[], &c[0], 1135, &Count::Targets(&targets), &s).unwrap(),
        0
    );
}

#[test]
fn trials_start_from_nothing_and_a_copy_adds_nothing() {
    let s = tiny(&[]);
    let c = climb(&Rule::Shortening, &s).unwrap();
    let r = &c.rounds[0];
    assert_eq!((r.found.complete, r.trial), (7, 96)); // definitions through cost 5
    let targets: HashSet<_> = r.targets.iter().collect();
    assert!(!targets.is_empty());
    let reached = |found: &search::Found| {
        let all = found
            .emitted
            .iter()
            .filter_map(|&(f, _)| outputs(&found.arena, f, 5, 100_000));
        all.filter(|o| targets.contains(o))
            .collect::<HashSet<_>>()
            .len()
    };
    assert_eq!(reached(&search(&arena(), &[], r.trial).unwrap()), 0);
    assert!(reached(&search(&arena(), &[], 1135).unwrap()) > 0);
    // Scores in the log match a second count, and the winner is the best.
    let first: Vec<_> = c.trials.iter().filter(|t| t[0] == 1 && t[1] == 1).collect();
    assert_eq!(first.len(), 8);
    assert_eq!(c.kept[0].score, first.iter().map(|t| t[3]).max());
    let found = search(&c.store, &[c.kept[0].id], r.trial).unwrap();
    let own = usize::from(targets.contains(&c.kept[0].outputs));
    assert_eq!(reached(&found) - own, c.kept[0].score.unwrap());
    assert_eq!(
        c.effort,
        c.rounds[..2]
            .iter()
            .map(|r| (8 + 4) * r.trial)
            .sum::<usize>()
    );
}

#[test]
fn passed_over_functions_return_and_kept_ones_do_not() {
    let s = tiny(&["candidates=1000"]);
    for rule in [Rule::Random(3), Rule::Hand(HAND)] {
        let c = climb(&rule, &s).unwrap();
        let kept: HashSet<_> = c.kept.iter().map(|k| &k.outputs).collect();
        assert_eq!(kept.len(), c.kept.len());
    }
    // Zero test appears in round 1 and is chosen after round 2.
    let c = climb(
        &Rule::Hand(HAND),
        &tiny(&["candidates=1000", "kept_per_round=1"]),
    )
    .unwrap();
    assert_eq!(c.kept[0].note, "addition");
    assert_eq!(c.kept.len(), 2);
    let c = climb(
        &Rule::Hand(&["addition", "zero_test"]),
        &tiny(&["candidates=1000", "kept_per_round=1"]),
    )
    .unwrap();
    assert_eq!((c.kept[1].note, c.kept[1].round), ("zero_test", 2));
}

#[test]
fn plain_search_agrees_with_the_loop_observer() {
    let s = tiny(&["rounds=1", "definitions_per_round=20000"]);
    let c = climb(&Rule::Random(1), &s).unwrap();
    assert_eq!(plain(20_000, &s).unwrap(), c.references(&s).unwrap());
}

#[test]
fn answers_medians_and_stalls() {
    let s = tiny(&[]);
    let answer = |main, plain, random: &[usize]| -> Vec<bool> {
        decide(main, plain, random, &s)
            .into_iter()
            .map(|x| x.1)
            .collect()
    };
    let mut random = vec![0; 19];
    random.push(5);
    assert_eq!(answer(3, 2, &random), [true, true, true, true]);
    assert_eq!(answer(2, 1, &random), [false, true, true, false]);
    assert_eq!(answer(3, 3, &random), [true, true, false, false]);
    random[0] = 3; // ties count against
    assert_eq!(answer(3, 2, &random), [true, false, true, false]);
    assert_eq!(ranked(&[1, 5, 5]), [1, 2, 0]);
    assert_eq!(median(&[3, 0, 1, 1]), 2);
    assert_eq!(climb::stall(&[1, 2, 5], 6), Some(3));
    assert_eq!(climb::stall(&[1, 2, 3, 4, 5], 6), None);
    assert_eq!(SplitMix(0).next(), 0xe220_a839_7b1d_cdaf);
    assert!(HAND.iter().all(|n| PANEL.iter().any(|p| p.name == *n)));
}

#[test]
fn a_small_experiment_completes_and_repeats() {
    let s = tiny(&["random_arms=2", "definitions_per_round=300"]);
    let root = std::env::temp_dir().join(format!("axio-07v2-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir(&root).unwrap();
    let (a, b) = (root.join("a"), root.join("b"));
    assert_eq!(experiment(&s, &a).unwrap(), experiment(&s, &b).unwrap());
    let mut files = 0;
    let mut stack = vec![a.clone()];
    while let Some(dir) = stack.pop() {
        for f in fs::read_dir(dir).unwrap() {
            let f = f.unwrap().path();
            if f.is_dir() {
                stack.push(f);
            } else {
                let twin = b.join(f.strip_prefix(&a).unwrap());
                assert_eq!(fs::read(&f).unwrap(), fs::read(twin).unwrap(), "{f:?}");
                files += 1;
            }
        }
    }
    assert!(files > 20);
    assert!(experiment(&s, &a).is_err()); // never overwrites a run
    if let Ok(keep) = std::env::var("AXIO_07V2_SAMPLE") {
        fs::rename(&a, keep).unwrap();
    }
    fs::remove_dir_all(&root).unwrap();
}
