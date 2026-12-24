use axio::{
    enumerate, observe, Arena,
    Definition::{self, Direct, Recursive},
    EvalError::{FuelExhausted, Overflow},
    Expr::{self, Call, Succ, Var, Zero},
    ExprId, FuncId, Observations,
};
use std::collections::{BTreeMap, HashMap, HashSet};

fn baseline() -> Arena {
    enumerate(6, 2, 1_000_000).unwrap()
}

fn grid(a: &Arena, m: usize) -> Observations {
    let obs = observe(a, m, 10_000, 268_435_456).unwrap();
    assert!(obs.membership.iter().all(Result::is_ok));
    assert_eq!(obs.membership.len(), a.ids().len());
    assert_eq!(
        obs.groups.iter().map(|g| g.member_count).sum::<usize>(),
        a.ids().len()
    );
    obs
}

fn group(obs: &Observations, id: FuncId) -> FuncId {
    *obs.membership[id.index()].as_ref().unwrap()
}

fn find(a: &Arena, syntax: &str) -> FuncId {
    a.ids().find(|&id| a.render(id) == syntax).unwrap()
}

#[test]
fn manual_programs_and_shared_fuel() {
    let mut a = Arena::new(100);
    let zero = a.intern(Zero).unwrap();
    let x = a.intern(Var(0)).unwrap();
    let y = a.intern(Var(1)).unwrap();
    let r = a.intern(Var(2)).unwrap();
    let next = a.intern(Succ(r)).unwrap();
    let identity = a.define(Direct { arity: 1, body: x }).unwrap();
    let pred = a
        .define(Recursive {
            arity: 1,
            base: zero,
            step: x,
        })
        .unwrap();
    let add = a
        .define(Recursive {
            arity: 2,
            base: x,
            step: next,
        })
        .unwrap();
    let step = a.intern(Call(add, Box::new([x, r]))).unwrap();
    let multiply = a
        .define(Recursive {
            arity: 2,
            base: zero,
            step,
        })
        .unwrap();
    assert_eq!(
        a.render(multiply),
        format!("(rec 2 0 (f{} $0 $2))", add.index())
    );
    assert_eq!(a.cost(multiply), 9);
    assert_eq!(a.eval(identity, &[7], 2), Ok(7));
    assert_eq!(a.eval(identity, &[7], 1), Err(FuelExhausted));
    assert_eq!(a.eval(pred, &[0], 2), Ok(0));
    assert_eq!(a.eval(pred, &[4], 10), Ok(3));
    assert_eq!(a.eval(pred, &[u64::MAX], 10), Err(FuelExhausted));
    assert_eq!(a.eval(add, &[3, 0], 2), Ok(3));
    assert_eq!(a.eval(add, &[3, 4], 14), Ok(7));
    assert_eq!(a.eval(add, &[3, 4], 13), Err(FuelExhausted));
    assert_eq!(a.eval(add, &[u64::MAX, 1], 5), Err(Overflow));
    // Two outer charges plus 6 per iteration and 3 per inner iteration.
    assert_eq!(a.eval(multiply, &[3, 2], 23), Ok(6));
    assert_eq!(a.eval(multiply, &[3, 2], 22), Err(FuelExhausted));

    let first = a.define(Direct { arity: 2, body: x }).unwrap();
    let reversed = a.intern(Call(first, Box::new([y, x]))).unwrap();
    let second = a
        .define(Direct {
            arity: 2,
            body: reversed,
        })
        .unwrap();
    assert_eq!(a.eval(second, &[3, 9], 6), Ok(9));
    let sx = a.intern(Succ(x)).unwrap();
    let left = a.intern(Call(first, Box::new([sx, zero]))).unwrap();
    let right = a.intern(Call(first, Box::new([zero, sx]))).unwrap();
    assert_eq!(a.eval_expr(left, &[u64::MAX], 3), Err(Overflow));
    assert_eq!(a.eval_expr(right, &[u64::MAX], 3), Err(FuelExhausted));
    assert_eq!(a.eval_expr(right, &[u64::MAX], 4), Err(Overflow));
}

fn has_call(a: &Arena, id: FuncId) -> bool {
    fn check(a: &Arena, owner: FuncId, e: ExprId) -> bool {
        match a.expr(e) {
            Expr::Zero | Expr::Var(_) => false,
            Succ(child) => check(a, owner, *child),
            Call(f, args) => {
                assert!(*f < owner && a.cost(*f) < a.cost(owner));
                assert_eq!(a.definition(*f).arity(), args.len());
                for &arg in args {
                    check(a, owner, arg);
                }
                true
            }
        }
    }
    match a.definition(id) {
        Direct { body, .. } => check(a, id, body),
        Recursive { base, step, .. } => check(a, id, base) | check(a, id, step),
    }
}

#[test]
fn generated_order_counts_and_dependencies() {
    let a = baseline();
    let mut seen = HashSet::new();
    let mut counts = [[0; 3]; 7];
    let mut last = (0, 0);
    for id in a.ids() {
        let def = a.definition(id);
        assert!(seen.insert(def));
        let key = (a.cost(id), def.arity());
        assert!(key >= last);
        last = key;
        let row = &mut counts[a.cost(id)];
        row[usize::from(matches!(def, Recursive { .. }))] += 1;
        row[2] += usize::from(has_call(&a, id));
    }
    assert_eq!(
        counts[1..],
        [
            [0, 0, 0],
            [5, 0, 0],
            [5, 11, 0],
            [5, 22, 0],
            [15, 33, 10],
            [89, 88, 128]
        ]
    );
    assert_eq!(a.ids().len(), 273);
    assert_eq!(
        a.ids().filter(|&id| a.definition(id).arity() == 1).count(),
        86
    );
    let first = find(&a, "(def 2 $0)");
    let swap = find(&a, &format!("(def 2 (f{} $1 $0))", first.index()));
    assert_eq!(a.eval(swap, &[8, 4], 10), Ok(4));
}

fn refinement(smaller: &Observations, larger: &Observations) -> BTreeMap<usize, usize> {
    let mut children: HashMap<_, HashSet<_>> = HashMap::new();
    let mut parent = HashMap::new();
    for (s, l) in smaller.membership.iter().zip(&larger.membership) {
        if let (Ok(s), Ok(l)) = (s, l) {
            assert_eq!(*parent.entry(*l).or_insert(*s), *s);
            children.entry(*s).or_default().insert(*l);
        }
    }
    let mut hist = BTreeMap::new();
    for set in children.values() {
        *hist.entry(set.len()).or_default() += 1;
    }
    hist
}

#[test]
fn partitions_and_splits() {
    let a = baseline();
    let [small, middle, large] = [1, 2, 5].map(|m| grid(&a, m));
    for (obs, expected) in [
        (&small, [5, 7, 13, 18, 26]),
        (&middle, [5, 10, 20, 30, 43]),
        (&large, [5, 10, 20, 30, 43]),
    ] {
        let mut layers = [0; 5];
        for g in &obs.groups {
            layers[a.cost(g.id) - 2] += 1;
        }
        assert_eq!(layers, expected);
    }
    assert_eq!(
        refinement(&small, &middle),
        BTreeMap::from([(1, 35), (2, 29), (3, 5)])
    );
    assert_eq!(refinement(&middle, &large), BTreeMap::from([(1, 108)]));
    for (lhs, rhs) in [
        ("(def 1 $0)", "(rec 1 0 (s 0))"),
        ("(rec 2 $0 (s $0))", "(rec 2 $0 (s $2))"),
    ] {
        let (x, y) = (find(&a, lhs), find(&a, rhs));
        assert_eq!(group(&small, x), group(&small, y));
        for obs in [&middle, &large] {
            assert_ne!(group(obs, x), group(obs, y));
        }
    }
}

#[test]
fn independent_identification() {
    let a = baseline();
    for m in [1, 2, 5] {
        let obs = grid(&a, m);
        let m = m as u64;
        let sums: Vec<_> = (0..=m).flat_map(|x| (0..=m).map(move |y| x + y)).collect();
        let g = obs
            .groups
            .iter()
            .find(|g| g.arity == 2 && g.outputs == sums)
            .unwrap();
        let matches: Vec<_> = a
            .ids()
            .filter(|&id| group(&obs, id) == g.id)
            .map(|id| (a.cost(id), a.render(id)))
            .collect();
        let mut expected = vec![(4, "(rec 2 $0 (s $2))".to_string())];
        if m == 1 {
            expected.insert(0, (4, "(rec 2 $0 (s $0))".to_string()));
        }
        assert_eq!(matches, expected);
        if m >= 2 {
            let pred: Vec<_> = (0..=m).map(|x| x.saturating_sub(1)).collect();
            let id = obs
                .groups
                .iter()
                .find(|g| g.arity == 1 && g.outputs == pred)
                .unwrap()
                .id;
            assert_eq!(a.cost(id), 3);
            assert_eq!(a.render(id), "(rec 1 0 $0)");
        }
    }
}

fn depends_on_accumulator(a: &Arena, id: FuncId) -> bool {
    let Definition::Recursive { arity, step, .. } = a.definition(id) else {
        return false;
    };
    let mut scope = vec![0; arity + 1];
    let low = a.eval_expr(step, &scope, 10000).unwrap();
    scope[arity] = 1;
    low != a.eval_expr(step, &scope, 10000).unwrap()
}

#[test]
fn composition_and_dependence() {
    let a = baseline();
    let calls: HashSet<_> = a.ids().filter(|&id| has_call(&a, id)).collect();
    assert_eq!(calls.len(), 138);
    assert_eq!(
        a.ids().filter(|&id| depends_on_accumulator(&a, id)).count(),
        39
    );
    for m in [2, 5] {
        let obs = grid(&a, m);
        let covered: HashSet<_> = a
            .ids()
            .filter(|id| !calls.contains(id))
            .map(|id| group(&obs, id))
            .collect();
        assert_eq!(covered.len(), 107);
        assert_eq!(obs.groups.iter().filter(|g| g.arity == 1).count(), 29);
        assert_eq!(obs.groups.iter().filter(|g| g.arity == 2).count(), 79);
        assert_eq!(
            obs.groups.iter().filter(|g| calls.contains(&g.id)).count(),
            1
        );
        let extra: Vec<_> = obs
            .groups
            .iter()
            .filter(|g| !covered.contains(&g.id))
            .collect();
        assert_eq!(extra.len(), 1);
        assert_eq!(extra[0].arity, 2);
        let side = m + 1;
        let mut ignored = 0;
        for g in &obs.groups {
            // Setting a base-side digit to zero gives the comparison index.
            if (0..g.arity).any(|j| {
                let stride = side.pow(j as u32);
                g.outputs
                    .iter()
                    .enumerate()
                    .all(|(i, &v)| v == g.outputs[i - (i / stride % side) * stride])
            }) {
                ignored += g.member_count;
            }
        }
        assert_eq!(ignored, 176);
        for (i, &v) in extra[0].outputs.iter().enumerate() {
            assert_eq!(v, (i / side).saturating_sub(1) as u64);
        }
    }
}

#[test]
fn failed_samples_do_not_enter_groups() {
    let a = baseline();
    let obs = observe(&a, 5, 2, 57984).unwrap();
    let pred = find(&a, "(rec 1 0 $0)");
    let failed = obs.membership[pred.index()].as_ref().unwrap_err();
    assert_eq!(failed.input, [1]);
    assert_eq!(failed.reason, FuelExhausted);
    assert_eq!(obs.groups.len(), 5);
    assert_eq!(obs.groups.iter().map(|g| g.member_count).sum::<usize>(), 5);
    assert_eq!(obs.membership.iter().filter(|x| x.is_err()).count(), 268);
}
