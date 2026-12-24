use super::*;
use order::{arms, learned, scheduled, size, stop_checks, uniform, validate, Arm};
use report::{covers, decide, first_cover, Milestone, Score};
use select::{closure, exclude, families, renumber, skeleton, uses_both, Classes};
use std::collections::{BTreeMap, HashSet};
use syntax::{parse, Equation};

// Two old operations plus a projection. No suite operation appears here.
const SMALL: &str = "function\tselected\tdefinition
0\ttrue\t(rec 2 $0 (s $2))
1\ttrue\t(def 2 $0)
2\ttrue\t(rec 2 0 (f0 $2 $0))
";

fn equation(defs: &[Definition], a: &str, b: &str) -> Equation {
    Equation(parse(a, defs, 3).unwrap(), parse(b, defs, 3).unwrap())
}

fn library() -> Library {
    Library::new(vec![
        ("(?0 $0 $1) = (?0 $1 $0)".into(), 3),
        ("$0 = (?0 $0 0)".into(), 1),
        ("(?0 (?1 $0 0) $1) = (?0 $0 $1)".into(), 2),
    ])
    .unwrap()
}

fn tiny() -> Plan {
    Plan {
        budget: 300,
        goal_limit: 50,
        candidate_limit: 200,
        min_largest: 5,
        window: 5,
        overlap: 5,
        match_min: 0,
        seeds: 2,
        term_size: 4,
        ..Plan::load().unwrap()
    }
}

#[test]
fn family_rules_and_transitive_exclusion() {
    let defs = definitions(
        "function\tselected\tdefinition
0\tfalse\t(rec 2 $0 (s $2))
1\tfalse\t(rec 2 (s $0) (s (s $2)))
2\tfalse\t(def 2 (f0 $1 $0))
3\tfalse\t(def 2 (f2 $0 0))
4\tfalse\t(def 2 $1)",
    )
    .unwrap();
    let mut classes = Classes::default();
    let class = classes.assign(&defs);
    // Successors do not separate operations, but different callees do.
    assert_eq!(skeleton(&defs[0], &class), skeleton(&defs[1], &class));
    assert_ne!(skeleton(&defs[2], &class), skeleton(&defs[3], &class));
    assert_eq!(closure(&defs, 3), BTreeSet::from([0, 2, 3]));
    let marked = HashSet::from([0]);
    assert_eq!(exclude(&defs, (0..5).collect(), &marked), [1, 4]);
    // Another archive numbers the same definitions differently.
    let other = definitions(
        "function\tselected\tdefinition\n0\tfalse\t(def 2 $1)\n1\tfalse\t(rec 2 $0 (s $2))\n2\tfalse\t(def 2 (f1 $1 $0))",
    )
    .unwrap();
    let renamed = classes.assign(&other);
    assert_eq!(renamed, [class[4], class[0], class[2]]);
    assert_eq!(skeleton(&other[2], &renamed), skeleton(&defs[2], &class));
    let arena = pool::build_arena(&defs).unwrap();
    let ids: Vec<_> = arena.ids().collect();
    let grid = |i: usize| select::signature(&arena, ids[i]);
    assert_eq!(grid(0), grid(2));
    assert_ne!(grid(0), grid(4));
    // 1-2 and 2-3 join all three, although 1-3 is unrelated.
    let family = families(&[1, 2, 3, 5], |a, b| b == a + 1);
    assert_eq!(family, BTreeMap::from([(1, 1), (2, 1), (3, 1), (5, 5)]));
    assert!(uses_both(&[0, 1, 1, 2], 2));
    assert!(!uses_both(&[0, 1, 0, 1], 2));
    assert!(!uses_both(&[0, 0, 1, 1], 2));
    let local = BTreeMap::from([(12, 0), (40, 1)]);
    assert_eq!(
        renumber("(def 2 (f40 (f12 $0) 0))", &local).unwrap(),
        "(def 2 (f1 (f0 $0) 0))"
    );
    assert!(renumber("(def 2 (f1 $0 0))", &local).is_err());
}

#[test]
fn orders_and_stop_checks() {
    let defs = definitions(SMALL).unwrap();
    let plan = tiny();
    let pool = Pool::build(&defs, &plan).unwrap();
    let n = pool.candidates.len();
    assert!(n > 50);
    let library = library();
    let ctx = context("test", SMALL, &defs, &pool, &library);
    let support = ctx.support();
    assert!(support.contains(&3) && support.contains(&0));
    let list = arms(&pool, &support, &plan);
    assert_eq!(list.len(), 8);
    let rank = |i: &usize| (pool.candidates[*i].size, std::cmp::Reverse(support[*i]), *i);
    assert!(list[1].order.windows(2).all(|w| rank(&w[0]) < rank(&w[1])));
    assert_eq!(support[list[7].order[0]], 3); // support first, whatever the size
    validate(&pool, &list).unwrap();
    // Without support the learned order is the baseline order.
    let none = learned(&pool, &vec![0; n]);
    assert_eq!(none.order, size(&pool).order);
    assert_eq!(scheduled(&pool, &none, None).order, none.order);
    // A schedule control sees strata, never the support of its choices.
    assert_ne!(list[2].order, list[1].order);
    assert_ne!(list[3].order, list[4].order);
    assert_ne!(uniform(n, 0).order, uniform(n, 1).order);
    let mut broken = arms(&pool, &support, &plan);
    broken[2].order = broken[0].order.clone();
    assert!(validate(&pool, &broken).is_err());
    broken[2].order[0] = broken[2].order[1];
    assert!(validate(&pool, &broken).is_err());
    let mut broken = arms(&pool, &support, &plan);
    broken[1].order.reverse();
    assert!(validate(&pool, &broken).is_err());

    // Synthetic orders exercise each failure separately.
    let arm = |name: &str, order: Vec<usize>| Arm {
        name: name.into(),
        order,
    };
    let guide: Vec<usize> = (0..25).collect();
    let far: Vec<usize> = (0..5).chain((5..25).rev()).collect();
    let plan = Plan {
        window: 10,
        overlap: 7,
        match_min: 5,
        ..plan
    };
    let failures = |support: &[usize], base: &[usize], schedule: &[usize]| -> Vec<String> {
        let list = [
            arm("size", base.to_vec()),
            arm("learned", guide.clone()),
            arm("schedule-ordered", schedule.to_vec()),
            arm("uniform-0", guide.clone()),
        ];
        // Five shared small candidates come first and must not count.
        let sizes: Vec<_> = (0..support.len())
            .map(|i| if i < 5 { 4 } else { 5 })
            .collect();
        stop_checks(support, &sizes, &list, &plan)
            .into_iter()
            .filter(|c| !c.pass)
            .map(|c| c.name)
            .collect()
    };
    let mut support = vec![0; 25];
    assert_eq!(failures(&support, &far, &far), ["template_matches"]);
    support[..2].fill(1);
    assert!(failures(&support, &far, &far).is_empty());
    assert_eq!(failures(&support, &guide, &far), ["overlap_size"]);
    assert_eq!(
        failures(&support, &far, &guide),
        ["overlap_schedule-ordered"]
    );
    assert_eq!(failures(&[1; 25], &far, &far), ["template_matches"]);
    let few: Vec<usize> = (0..14).collect();
    let list = [arm("size", few.clone()), arm("learned", few)];
    let sizes = [[4; 5].as_slice(), &[5; 9]].concat();
    let small = stop_checks(&[0; 14], &sizes, &list, &plan);
    assert!(small[0].name == "largest_size_candidates" && !small[0].pass);
}

#[test]
fn pool_removes_renamings_and_single_unfolds() {
    let defs = definitions(SMALL).unwrap();
    let pool = Pool::build(&defs, &tiny()).unwrap();
    let has = |a: &str, b: &str| {
        let key = pattern::key(&equation(&defs, a, b));
        pool.candidates
            .iter()
            .filter(|c| pattern::key(&c.equation) == key)
            .count()
    };
    assert_eq!(has("(f0 $0 $1)", "(f0 $1 $0)"), 1);
    assert_eq!(has("(f0 $0 0)", "$0"), 0); // one unfold
    assert_eq!(has("(f1 $2 $1)", "$2"), 0); // one unfold
    assert_eq!(has("(f0 0 $0)", "$0"), 1); // needs induction
    let keys: HashSet<_> = pool
        .candidates
        .iter()
        .map(|c| pattern::key(&c.equation))
        .collect();
    assert_eq!(keys.len(), pool.candidates.len());
}

#[test]
fn instance_counting() {
    let defs = definitions(SMALL).unwrap();
    let e = |a, b| equation(&defs, a, b);
    let swap = e("(f0 $0 $1)", "(f0 $1 $0)");
    let flipped = e("(f0 0 $2)", "(f0 $2 0)");
    let special = e("(f0 (s $0) 0)", "(f0 0 (s $0))");
    let other = e("(f0 $0 $1)", "(f0 $1 $1)");
    assert!(covers(&swap, &flipped) && covers(&flipped, &special));
    assert!(!covers(&flipped, &swap) && !covers(&swap, &other) && !covers(&other, &swap));
    // The general equation arrives last, yet covers both earlier ones.
    assert_eq!(
        first_cover(&[&special, &flipped, &swap]),
        [Some(1), Some(2), None]
    );
    // Mutual instances count once.
    let renamed = e("(f0 $2 $0)", "(f0 $0 $2)");
    assert_eq!(
        first_cover(&[&swap, &renamed, &other]),
        [None, Some(0), None]
    );
    // A variable side can stand for any head, in either orientation.
    let unit = e("$0", "(f0 0 $0)");
    let instance = e("(f0 0 (s $1))", "(s $1)");
    assert_eq!(first_cover(&[&instance, &unit]), [Some(1), None]);
}

#[test]
fn budgets_and_decision() {
    let plan = tiny();
    assert_eq!(arm::stop(299, 199, 500, &plan), None);
    assert_eq!(arm::stop(300, 1, 500, &plan), Some(Stop::Expansions));
    assert_eq!(arm::stop(299, 200, 500, &plan), Some(Stop::Candidates));
    assert_eq!(arm::stop(299, 20, 20, &plan), Some(Stop::Pool));
    assert!(acceptable(Stop::Expansions, 50, 100));
    assert!(!acceptable(Stop::Expansions, 51, 100) && !acceptable(Stop::Candidates, 5, 100));

    let void = |name, stop, largest| report::inconclusive(name, stop, largest, &plan);
    assert!(!void("learned", Stop::Expansions, 5) && void("learned", Stop::Expansions, 4));
    assert!(void("size", Stop::Pool, 5) && void("schedule-1", Stop::Expansions, 4));
    assert!(!void("uniform-0", Stop::Expansions, 0) && void("uniform-0", Stop::Candidates, 9));
    assert!(!void("support-first", Stop::Candidates, 0));

    let names: Vec<String> = [
        "size",
        "learned",
        "schedule-ordered",
        "schedule-0",
        "uniform-0",
    ]
    .map(Into::into)
    .into();
    let verdict = |primary: [usize; 5], operations: [usize; 2], inconclusive: bool| {
        let scores: Vec<_> = primary
            .iter()
            .enumerate()
            .map(|(i, &primary)| Score {
                milestones: vec![Milestone {
                    taken: 0,
                    checked: 0,
                    primary,
                }],
                operations: *operations.get(i).unwrap_or(&0),
                largest: [0; 3],
                inconclusive: inconclusive && i == 4,
            })
            .collect();
        decide(&names, &scores).0
    };
    assert_eq!(verdict([4, 6, 5, 5, 9], [2, 2], false), Verdict::Helps);
    assert_eq!(
        verdict([6, 6, 5, 5, 0], [2, 2], false),
        Verdict::DoesNotHelp
    );
    assert_eq!(
        verdict([4, 6, 6, 5, 0], [2, 2], false),
        Verdict::DoesNotHelp
    );
    assert_eq!(
        verdict([4, 6, 5, 6, 0], [2, 2], false),
        Verdict::DoesNotHelp
    );
    assert_eq!(
        verdict([4, 6, 5, 5, 0], [3, 2], false),
        Verdict::DoesNotHelp
    );
    assert_eq!(
        verdict([4, 6, 5, 5, 0], [2, 2], true),
        Verdict::Inconclusive
    );
}

#[test]
fn generate_and_replay_every_arm() {
    let root = std::env::temp_dir().join(format!("axio-06-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let plan = tiny();
    let go = |name: &str, replay: bool| -> Result<(Verdict, Vec<Run>)> {
        let path = root.join(name);
        if !replay {
            fs::create_dir(&path)?;
        }
        compare("test", SMALL, &library(), &plan, &Output { path, replay })
    };
    let (_, runs) = go("a", false).unwrap();
    assert_eq!(runs.len(), 8);
    for r in &runs {
        assert!(r.events.windows(2).all(|w| w[0].spent <= w[1].spent));
        assert!(r.spent() <= plan.budget && r.events.len() <= plan.candidate_limit);
        assert!(r.theorems().count() > 0);
    }
    go("b", false).unwrap();
    for name in [
        "summary.tsv",
        "theorems.tsv",
        "arms/learned/certificates.txt",
    ] {
        assert_eq!(
            fs::read(root.join("a").join(name)).unwrap(),
            fs::read(root.join("b").join(name)).unwrap()
        );
    }
    go("a", true).unwrap();
    // Altered costs, proofs and results must all be rejected.
    for name in [
        "arms/size/events.tsv",
        "arms/learned/certificates.txt",
        "summary.tsv",
    ] {
        let path = root.join("a").join(name);
        let text = fs::read_to_string(&path).unwrap();
        let end = text.trim_end().rfind('\n').unwrap();
        fs::write(&path, &text[..end + 1]).unwrap();
        assert!(go("a", true).is_err(), "{name}");
        fs::write(&path, text).unwrap();
    }
    // Suite B refuses a run that is not a verified, positive suite A.
    assert!(unlock(&root.join("a"), &root.join("missing")).is_err());
    fs::remove_dir_all(&root).unwrap();
}
