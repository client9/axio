use super::*;

#[test]
fn with_merging_off_the_search_matches_the_original() {
    let old = axio::enumerate(8, 2, 1_000_000).unwrap();
    let limits = Limits {
        effort: usize::MAX,
        cost: 8,
    };
    let new = Search::run(Mode::Plain, limits, tests(5, 40, 20), &mut ()).unwrap();
    assert_eq!(old.ids().len(), new.arena.ids().len());
    for id in old.ids() {
        assert_eq!(
            (old.render(id), old.cost(id)),
            (new.arena.render(id), new.arena.cost(id))
        );
    }
    let seen = axio::observe(&old, 5, 100_000, 1 << 30).unwrap();
    assert_eq!(seen.groups.len(), new.found.len());
    for g in seen.groups {
        assert_eq!(new.found[&(g.arity, search::digest(&g.outputs))].id, g.id);
    }
}

fn run(mode: Mode, effort: usize, cost: usize, wide: u64) -> Search {
    Search::run(mode, Limits { effort, cost }, tests(wide, 40, 20), &mut ()).unwrap()
}

#[test]
fn merging_loses_nothing_through_cost_ten() {
    let plain = run(Mode::Plain, usize::MAX, 10, 12);
    for mode in [Mode::Functions, Mode::Full] {
        let s = run(mode, usize::MAX, 10, 12);
        assert!(missing(&plain, &s, &tests(12, 40, 20))
            .iter()
            .all(|l| l.fuel_only));
        assert!(s.tally.effort < plain.tally.effort);
    }
}

#[test]
fn a_wider_check_separates_functions_that_agree_through_five() {
    // Both searches see the same definitions through cost 10. Only the wider
    // one tells apart functions that first differ above 5.
    let (narrow, wide) = (
        run(Mode::Plain, usize::MAX, 10, 5),
        run(Mode::Plain, usize::MAX, 10, 12),
    );
    assert_eq!(narrow.tally.definitions, wide.tally.definitions);
    assert!(narrow.tally.distinct < wide.tally.distinct);
}

#[test]
fn effort_counts_expressions_and_definitions_and_is_a_hard_limit() {
    for mode in [Mode::Plain, Mode::Functions, Mode::Full] {
        let s = run(mode, 20_000, usize::MAX, 12);
        assert_eq!(s.tally.effort, 20_000);
        assert_eq!(s.tally.effort, s.tally.expressions + s.tally.definitions);
        assert_eq!(s.tally, run(mode, 20_000, usize::MAX, 12).tally);
    }
}

#[test]
fn dropped_definitions_are_still_seen() {
    struct Count(usize);
    impl search::Watch for Count {
        fn see(
            &mut self,
            _: &mut axio::Arena,
            _: axio::Definition,
            _: &search::Outputs,
            _: &search::Tally,
        ) -> std::result::Result<(), Fail> {
            self.0 += 1;
            Ok(())
        }
    }
    let mut c = Count(0);
    let limits = Limits {
        effort: 20_000,
        cost: usize::MAX,
    };
    let s = Search::run(Mode::Full, limits, tests(12, 40, 20), &mut c).unwrap();
    assert_eq!(c.0, s.tally.definitions - s.tally.failed);
    assert!(c.0 > s.tally.distinct);
}

#[test]
fn values_match_the_original_evaluator_when_remembered() {
    let s = run(Mode::Full, 20_000, usize::MAX, 12);
    let mut v = values::Values::new(100_000);
    v.grow(s.arena.ids().len());
    for id in s.arena.ids().step_by(7) {
        for p in values::tuples(s.arena.definition(id).arity(), 18)
            .iter()
            .step_by(5)
        {
            let want = s.arena.eval(id, p, 100_000).unwrap_or(values::FAIL);
            assert_eq!(
                [v.call(&s.arena, id, p), v.call(&s.arena, id, p)],
                [want; 2]
            );
        }
    }
}

/// Show one hand-written definition to a fresh observer.
fn show(build: impl Fn(&mut axio::Arena) -> axio::Definition) -> Vec<&'static str> {
    use search::Watch;
    let mut a = axio::Arena::new(1_000_000);
    let d = build(&mut a);
    let id = a.define(d).unwrap();
    let mut row = Vec::new();
    for p in values::tuples(d.arity(), 12) {
        row.push(a.eval(id, &p, 100_000).unwrap_or(values::FAIL));
    }
    let mut o = Observer::new(12);
    o.see(&mut a, d, &row, &search::Tally::default()).unwrap();
    let hits = o.hits.iter().zip(PANEL);
    hits.filter(|(h, _)| h.is_some())
        .map(|(_, p)| p.name)
        .collect()
}

fn recursive(
    a: &mut axio::Arena,
    arity: usize,
    base: axio::Expr,
    step: axio::Expr,
) -> axio::Definition {
    let (base, step) = (a.intern(base).unwrap(), a.intern(step).unwrap());
    axio::Definition::Recursive { arity, base, step }
}

fn predecessor(a: &mut axio::Arena) -> axio::Definition {
    recursive(a, 1, axio::Expr::Zero, axio::Expr::Var(0))
}

fn subtraction(a: &mut axio::Arena) -> axio::Definition {
    let p = predecessor(a);
    let p = a.define(p).unwrap();
    let v = a.intern(axio::Expr::Var(2)).unwrap();
    recursive(a, 2, axio::Expr::Var(0), axio::Expr::Call(p, [v].into()))
}

#[test]
fn the_observer_recognizes_written_definitions() {
    assert_eq!(show(predecessor), ["predecessor"]);
    assert_eq!(show(subtraction), ["truncated_subtraction"]);
    // min(x, y) = x - (x - y)
    let minimum = |a: &mut axio::Arena| {
        let s = subtraction(a);
        let s = a.define(s).unwrap();
        let [x, y] = [0, 1].map(|j| a.intern(axio::Expr::Var(j)).unwrap());
        let inner = a.intern(axio::Expr::Call(s, [x, y].into())).unwrap();
        let body = a.intern(axio::Expr::Call(s, [x, inner].into())).unwrap();
        axio::Definition::Direct { arity: 2, body }
    };
    assert_eq!(show(minimum), ["minimum"]);
}

#[test]
fn agreement_only_on_small_inputs_is_not_a_match() {
    // Half of min(x, 14) equals half of x through 14 and differs later.
    let half = PANEL.iter().find(|p| p.name == "floor_of_half").unwrap();
    let capped: Vec<u64> = (0..=30).map(|x: u64| x.min(14) / 2).collect();
    assert!(half.fits(&capped[..13], 1, 12));
    assert!(!half.fits(&capped, 1, half.check_max(observer::CHECKS)));
}

#[test]
fn watching_does_not_change_the_search() {
    for (_, mode) in ARMS {
        let (_, t) = watched(mode, 20_000).unwrap();
        assert_eq!(t, run_at(mode, 20_000));
    }
}

fn run_at(mode: Mode, effort: usize) -> search::Tally {
    let limits = Limits {
        effort,
        cost: usize::MAX,
    };
    Search::run(mode, limits, settings(), &mut ())
        .unwrap()
        .tally
}

#[test]
fn a_smaller_budget_is_a_prefix_of_a_larger_one() {
    for (_, mode) in ARMS {
        let (small, large) = (
            watched(mode, 5_000).unwrap().0,
            watched(mode, 20_000).unwrap().0,
        );
        assert_eq!(small.basics(5_000), large.basics(5_000));
        for (s, l) in small.hits.iter().zip(&large.hits) {
            if let Some(s) = s {
                assert_eq!(s.text, l.as_ref().unwrap().text);
            }
        }
    }
}

#[test]
fn the_decision_needs_both_conditions() {
    assert_eq!(decide(3, 1), [true, true]);
    assert_eq!(decide(3, 2), [true, false]);
    assert_eq!(decide(2, 0), [false, true]);
}
