use axio::{enumerate, enumerate_with_reuse, Arena, FuncId};

fn find(a: &Arena, syntax: &str) -> FuncId {
    a.ids().find(|&id| a.render(id) == syntax).unwrap()
}

#[test]
fn cost_and_budget_boundaries() {
    let seed = enumerate(4, 2, 1000).unwrap();
    let unary = find(&seed, "(rec 1 (s 0) 0)");
    let rounds = [(4, &[unary][..])];
    let n = seed.ids().len();
    assert!(enumerate_with_reuse(&rounds, 6, n - 1).is_err());
    let a = enumerate_with_reuse(&rounds, 6, n + 1).unwrap();
    assert_eq!(a.ids().len(), n + 1);
    for id in seed.ids() {
        assert_eq!(seed.render(id), a.render(id));
        assert_eq!(seed.cost(id), a.cost(id));
    }
    let new = a.ids().last().unwrap();
    assert_eq!(a.cost(new), 4);
    assert_eq!(a.render(new), format!("(def 1 (f{} 0))", unary.index()));
    assert_eq!(a.eval(new, &[5], 100), Ok(1));
    assert!(enumerate_with_reuse(&[(3, &[unary])], 6, 100).is_err());
    assert!(enumerate_with_reuse(&[(4, &[unary]), (6, &[unary])], 8, 10000).is_err());
    assert!(enumerate_with_reuse(&[(6, &[find(&seed, "(def 1 $0)")])], 8, 10000).is_err());
}

#[test]
fn repeated_promotion_preserves_dependencies_and_evaluation() {
    let seed = enumerate(4, 2, 1000).unwrap();
    let add = find(&seed, "(rec 2 $0 (s $2))");
    let stage = enumerate_with_reuse(&[(4, &[add])], 6, usize::MAX).unwrap();
    let mul = find(&stage, &format!("(rec 2 0 (f{} $0 $2))", add.index()));
    let shifted = find(&stage, &format!("(rec 2 $0 (f{} $0 $2))", add.index()));
    assert_eq!(stage.cost(mul), 6);
    let next = enumerate_with_reuse(&[(4, &[add]), (6, &[mul, shifted])], 7, usize::MAX).unwrap();
    for id in stage.ids() {
        assert_eq!(stage.render(id), next.render(id));
        assert_eq!(stage.cost(id), next.cost(id));
    }
    let square = find(&next, &format!("(def 1 (f{} $0 $0))", mul.index()));
    let power = find(&next, &format!("(rec 2 (s 0) (f{} $2 $0))", mul.index()));
    let fact = find(
        &next,
        &format!("(rec 1 (s 0) (f{} $1 $0))", shifted.index()),
    );
    assert_eq!(
        (next.cost(square), next.cost(power), next.cost(fact)),
        (5, 7, 7)
    );
    for x in 0u64..=6 {
        assert_eq!(next.eval(square, &[x], 10000), Ok(x * x));
        assert_eq!(next.eval(fact, &[x], 100000), Ok((1..=x).product()));
        for y in 0..=5 {
            assert_eq!(next.eval(mul, &[x, y], 10000), Ok(x * y));
            assert_eq!(next.eval(power, &[x, y], 1000000), Ok(x.pow(y as u32)));
        }
    }
}
