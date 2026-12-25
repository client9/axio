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
