use super::*;
use outcome::{decide, inconclusive, twice_median};
use shapes::{passes, ranking, stop_checks, Shape};
use stage::stop;
use std::collections::HashSet;

const SMALL: &str = "function\tselected\tdefinition
0\ttrue\t(rec 2 $0 (s $2))
1\ttrue\t(def 2 $0)
2\ttrue\t(rec 2 0 (f0 $2 $0))
";

fn tiny() -> (Plan, Settings) {
    let plan = Plan {
        term_size: 4,
        ..Plan::load().unwrap()
    };
    let settings = Settings {
        shared: 200_000,
        measured: 400,
        quota: 3,
        learned: (20, 3),
        random: (30, 4),
        frequent: (40, 2),
        exceed: 4,
        largest: 20,
        matched: (0, 100),
        windows: [10, 20],
        overlap: 100,
        min_taken: 5,
        ..Settings::load().unwrap()
    };
    (plan, settings)
}

fn library() -> Library {
    Library::new(vec![
        ("(?0 (?1 $0 0) $1) = (?0 $0 $1)".into(), 2),
        ("(?0 $0 (s $1)) = (?0 $0 (s $1))".into(), 1),
    ])
    .unwrap()
}

fn shape(stratum: usize, score: usize, members: std::ops::Range<usize>) -> Shape {
    Shape {
        stratum,
        score,
        members: members.collect(),
    }
}

#[test]
fn passes_limit_each_shape_and_rankings_break_ties() {
    let shapes = [shape(0, 0, 0..5), shape(1, 7, 5..6), shape(2, 7, 6..10)];
    assert_eq!(
        passes(&shapes, &[1, 0, 2], 2),
        [5, 0, 1, 6, 7, 2, 3, 8, 9, 4]
    );
    let orders: HashSet<_> = (0..20).map(|k| ranking(&shapes, k, |s| s.score)).collect();
    assert_eq!(orders, HashSet::from([vec![1, 2, 0], vec![2, 1, 0]]));
    let count = ranking(&shapes, 3, |s| s.members.len());
    assert_eq!(count, [0, 2, 1]);
    let free: HashSet<_> = (0..50).map(|k| ranking(&shapes, k, |_| 0)).collect();
    assert_eq!(free.len(), 6);
}

#[test]
fn every_stop_check_can_fail_alone() {
    let (_, base) = tiny();
    let s = Settings {
        largest: 20,
        matched: (5, 75),
        windows: [4, 8],
        overlap: 75,
        ..base
    };
    let failures = |scores: [usize; 2], n: usize, control: &str, copy: usize| -> Vec<String> {
        let split = Split {
            shared: vec![],
            largest: (0..n).collect(),
            shapes: vec![shape(0, scores[0], 0..n / 2), shape(1, scores[1], n / 2..n)],
        };
        let guide: Vec<usize> = (0..n).collect();
        // The first `copy` choices agree, then the control takes the far end.
        let near: Vec<usize> = (0..copy).chain((copy..n).rev()).collect();
        let far: Vec<usize> = (0..n).rev().collect();
        let mut arms = vec![Arm {
            name: "learned-00".into(),
            order: guide,
        }];
        for name in ["key", "frequent-00", "random-00"] {
            let order = if shapes::kind(name) == control {
                &near
            } else {
                &far
            };
            arms.push(Arm {
                name: name.into(),
                order: order.clone(),
            });
        }
        stop_checks(&split, &arms, &s)
            .into_iter()
            .filter(|c| !c.pass)
            .map(|c| c.name)
            .collect()
    };
    assert!(failures([1, 0], 40, "none", 0).is_empty());
    assert!(failures([1, 0], 40, "key", 3).is_empty()); // exactly 75%
    assert_eq!(failures([0, 0], 40, "none", 0), ["matched_shapes"]);
    assert_eq!(failures([1, 1], 40, "none", 0), ["matched_shapes"]);
    assert_eq!(failures([1, 0], 18, "none", 0), ["largest_size_candidates"]);
    for control in ["key", "frequent", "random"] {
        assert_eq!(
            failures([1, 0], 40, control, 4),
            [format!("overlap_{control}_4")]
        );
        assert_eq!(
            failures([1, 0], 40, control, 7),
            [
                format!("overlap_{control}_4"),
                format!("overlap_{control}_8")
            ]
        );
    }
}

#[test]
fn limits_medians_and_conditions() {
    let l = Limits {
        budget: 10,
        goal: 5,
        candidates: 4,
    };
    assert_eq!(stop(9, 3, 9, l), None);
    assert_eq!(stop(10, 3, 9, l), Some(Stop::Expansions));
    assert_eq!(stop(9, 4, 9, l), Some(Stop::Candidates));
    assert_eq!(stop(10, 3, 3, l), Some(Stop::Finished));
    let ok = Stop::Expansions;
    let void = |random: [usize; 3], stop: Stop, key: usize| {
        let [a, b, c] = random;
        let arms = [
            ("key", ok, key),
            ("random-00", ok, a),
            ("random-01", stop, b),
            ("random-02", ok, c),
        ];
        inconclusive(&arms, 5)
    };
    assert!(!void([1, 5, 9], ok, 5)); // one slow arm is tolerated
    assert!(void([1, 4, 9], ok, 5)); // a slow median is not
    assert!(void([9, 9, 9], ok, 4)); // nor a slow group of one
    assert!(void([9, 9, 9], Stop::Finished, 9) && void([9, 9, 9], Stop::Candidates, 9));
    assert_eq!(twice_median(&[3, 1, 2]), 4);
    assert_eq!(twice_median(&[4, 1, 2, 3]), 5);

    // Learned runs 9, 10, 11 and 12 have median 10.5.
    let verdict = |random: [usize; 4], frequent: [usize; 2], key: usize, short: bool| {
        let mut arms = vec![("key".to_string(), key)];
        let mut add = |kind: &str, values: &[usize]| {
            for (k, &v) in values.iter().enumerate() {
                arms.push((format!("{kind}-{k:02}"), v));
            }
        };
        add("learned", &[12, 9, 10, 11]);
        add("random", &random);
        add("frequent", &frequent);
        let (verdict, conditions) = decide(&arms, 3, short);
        (verdict, conditions.iter().map(|c| c.1).collect::<Vec<_>>())
    };
    // One random arm may win when three of four must lose.
    let good = (Verdict::Helps, vec![true; 3]);
    assert_eq!(verdict([10, 10, 10, 99], [10, 10], 10, false), good);
    let bad = |i: usize| (Verdict::DoesNotHelp, (0..3).map(|k| k != i).collect());
    assert_eq!(verdict([10, 10, 11, 99], [10, 10], 10, false), bad(0));
    assert_eq!(verdict([10; 4], [10, 11], 10, false), bad(1)); // equal medians
    assert_eq!(verdict([10; 4], [10, 10], 11, false), bad(2));
    assert_eq!(
        verdict([10; 4], [10, 10], 10, true).0,
        Verdict::Inconclusive
    );
}

#[test]
fn arms_share_the_first_stage_and_replay() {
    let root = std::env::temp_dir().join(format!("axio-06v2-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let (plan, s) = tiny();
    let go = |name: &str, replay: bool| -> Result<(Verdict, Vec<Run>)> {
        let path = root.join(name);
        if !replay {
            fs::create_dir(&path)?;
        }
        compare(
            "test",
            SMALL,
            &library(),
            &plan,
            &s,
            &Output { path, replay },
        )
    };
    let (verdict, runs) = go("a", false).unwrap();
    assert_ne!(verdict, Verdict::Uninformative);
    assert_eq!(runs.len(), 10);
    let read = |name: &str| fs::read_to_string(root.join("a").join(name)).unwrap();

    // Every arm continues the shared numbering and cites shared theorems.
    let shared = read("shared/certificates.txt").matches("06-v2\t").count();
    assert!(shared > 0);
    let mut cites = false;
    for r in &runs {
        let edges = read(&format!("arms/{}/dependencies.tsv", r.name));
        for line in edges.lines().skip(1) {
            let (a, b) = line.split_once('\t').unwrap();
            let (a, b): (usize, usize) = (a.parse().unwrap(), b.parse().unwrap());
            assert!(a >= shared && b < a);
            cites |= b < shared;
        }
        assert!(r.spent() <= s.measured);
    }
    assert!(cites);

    // The equal-candidate table counts exactly the first events of each arm.
    for (line, r) in read("fixed.tsv").lines().skip(1).zip(&runs) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f[0], r.name);
        if r.events.len() < s.min_taken {
            assert_eq!(f[2], "-");
        } else {
            let first = &r.events[..s.min_taken];
            let n = first.iter().filter(|e| e.status == "checked").count();
            assert_eq!(f[2], (shared + n).to_string());
            assert_eq!(f[4], first.last().unwrap().spent.to_string());
        }
    }

    // Shape-ordered arms take the members of each shape in one common order.
    let defs = definitions(SMALL).unwrap();
    let pool = Pool::build(&defs, &plan).unwrap();
    let lib = library();
    let support = context("test", SMALL, &defs, &pool, &lib).support();
    let split = Split::new(&pool, &support, s.within);
    let sizes: HashSet<_> = split
        .largest
        .iter()
        .map(|&i| pool.candidates[i].size)
        .collect();
    assert_eq!(sizes, HashSet::from([8]));
    assert!(split.shared.iter().all(|&i| pool.candidates[i].size < 8));
    let arms = shapes::arms(&split, &s);
    shapes::validate(&split, &arms).unwrap();
    for x in &split.shapes {
        for a in &arms[1..] {
            let taken: Vec<_> = a
                .order
                .iter()
                .copied()
                .filter(|i| x.members.contains(i))
                .collect();
            assert_eq!(taken, x.members);
        }
    }

    go("b", false).unwrap();
    for name in [
        "summary.tsv",
        "theorems.tsv",
        "arms/learned-01/certificates.txt",
    ] {
        let other = fs::read_to_string(root.join("b").join(name)).unwrap();
        assert_eq!(read(name), other);
    }
    go("a", true).unwrap();
    for name in [
        "shared/certificates.txt",
        "arms/key/events.tsv",
        "groups.tsv",
    ] {
        let text = read(name);
        let end = text.trim_end().rfind('\n').unwrap();
        fs::write(root.join("a").join(name), &text[..end + 1]).unwrap();
        assert!(go("a", true).is_err(), "{name}");
        fs::write(root.join("a").join(name), text).unwrap();
    }
    fs::remove_dir_all(&root).unwrap();
}
