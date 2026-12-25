use super::*;
use climb::Climb;

fn tally(mode: Mode, effort: usize, thrifty: bool) -> search::Tally {
    plain_search(
        mode,
        effort,
        Tests {
            thrifty,
            ..settings()
        },
    )
    .unwrap()
    .0
    .tally
}

#[test]
fn without_the_fix_the_search_matches_experiment_08() {
    // Recorded from the frozen program: fit MODE 200000 12 40 20 none.
    let t = tally(Mode::Full, 200_000, false);
    assert_eq!(
        (
            t.expressions,
            t.expressions_kept,
            t.definitions,
            t.failed,
            t.complete,
            t.distinct
        ),
        (170_008, 9_817, 29_992, 27, 13, 17_357)
    );
    assert_eq!(t.replaced, 0);
    assert!(tally(Mode::Full, 200_000, true).replaced > 0);
}

#[test]
fn work_is_the_fuel_the_library_uses() {
    let (s, _) = plain_search(Mode::Full, 20_000, settings()).unwrap();
    let mut v = values::Values::new(100_000);
    v.grow(s.arena.ids().len());
    for id in s.arena.ids().step_by(11) {
        for p in values::tuples(s.arena.definition(id).arity(), 18)
            .iter()
            .step_by(7)
        {
            for _ in 0..2 {
                let (value, work) = v.call(&s.arena, id, p);
                match s.arena.eval(id, p, 100_000) {
                    Ok(want) => {
                        assert_eq!(value, want);
                        // Exactly this much fuel is enough.
                        assert!(s.arena.eval(id, p, work).is_ok());
                        assert!(s.arena.eval(id, p, work - 1).is_err());
                    }
                    Err(_) => assert_eq!((value, work), (values::FAIL, 100_000)),
                }
            }
        }
    }
}

#[test]
fn replacing_copies_changes_no_lowest_cost() {
    let run = |thrifty| {
        let limits = Limits {
            effort: usize::MAX,
            cost: 12,
        };
        let empty = axio::Arena::new(1);
        Search::run(
            Mode::Full,
            limits,
            Tests {
                thrifty,
                ..settings()
            },
            (&empty, NONE),
            &mut (),
        )
        .unwrap()
    };
    let (old, new) = (run(false), run(true));
    assert!(new.tally.replaced > 0);
    assert!(missing(&old, &new, &settings()).1.is_empty());
    assert!(missing(&new, &old, &settings()).1.is_empty());
}

fn short(rule: &Rule) -> Climb {
    climb(
        rule,
        &Settings {
            rounds: 3,
            ..plan(20_000)
        },
    )
    .unwrap()
}

#[test]
fn kept_functions_cost_one_and_are_not_kept_twice() {
    let c = short(&Rule::Hand(&[
        "addition",
        "zero_test",
        "truncated_subtraction",
        "doubling",
    ]));
    let notes: Vec<_> = c.kept.iter().map(|k| k.note).collect();
    assert_eq!(
        notes,
        ["addition", "zero_test", "truncated_subtraction", "doubling"]
    );
    // Addition costs 4 to define, and multiplication 9 with it. A call to a
    // cheap addition saves 3.
    let ids: Vec<_> = c.kept[..1].iter().map(|k| k.id).collect();
    let mut o = Observer::new(12);
    let limits = Limits {
        effort: 20_000,
        cost: usize::MAX,
    };
    Search::run(Mode::Full, limits, settings(), (&c.store, &ids), &mut o).unwrap();
    let i = PANEL
        .iter()
        .position(|p| p.name == "multiplication")
        .unwrap();
    assert_eq!(o.hits[i].as_ref().unwrap().cost, 6);
}

#[test]
fn arms_repeat_exactly_and_seeds_differ() {
    let show = |c: &Climb| {
        c.kept
            .iter()
            .map(|k| c.store.render(k.id))
            .collect::<Vec<_>>()
    };
    let (a, b, other) = (
        short(&Rule::Random(1)),
        short(&Rule::Random(1)),
        short(&Rule::Random(2)),
    );
    assert_eq!((show(&a), &a.tallies), (show(&b), &b.tallies));
    assert_ne!(show(&a), show(&other));
    assert!(a.tallies.iter().all(|t| t.effort == 20_000));
}

#[test]
fn fresh_functions_are_what_they_say() {
    let value = |name: &str, x, y| {
        let p = observer::FRESH.iter().find(|p| p.name == name).unwrap();
        (p.rule)(x, y).unwrap()
    };
    assert_eq!(value("least_common_multiple", 4, 6), 12);
    assert_eq!(value("least_common_multiple", 0, 6), 0);
    assert_eq!(value("number_of_divisors", 12, 0), 6);
    assert_eq!(
        [9, 8, 0].map(|x| value("perfect_square_test", x, 0)),
        [1, 0, 1]
    );
    assert_eq!(
        [8, 6, 0].map(|x| value("power_of_two_test", x, 0)),
        [1, 0, 0]
    );
    assert_eq!(value("floor_of_third", 11, 0), 3);
    assert_eq!([6, 7].map(|x| value("collatz_step", x, 0)), [3, 22]);
}

#[test]
fn the_decision_counts_ties_against_both_answers() {
    let random = |high: usize| [vec![3; high], vec![2; 20 - high]].concat();
    assert_eq!(decide(&random(15), 9, 2), (15, 20, true, true));
    assert_eq!(decide(&random(14), 9, 2), (14, 20, false, true));
    assert_eq!(decide(&random(1), 3, 2), (1, 19, false, true));
    assert_eq!(decide(&random(2), 3, 2), (2, 18, false, false));
}
