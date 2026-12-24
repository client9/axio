use crate::{Arena, Definition, Expr, ExprId, FuncId};

type Buckets = Vec<Vec<Vec<ExprId>>>;

/// Generate syntax in cost order. No observations enter this interface.
pub fn enumerate(
    max_cost: usize,
    max_arity: usize,
    max_nodes: usize,
) -> Result<Arena, &'static str> {
    if !(1..=10).contains(&max_cost) {
        return Err("--max-cost must be 1..10");
    }
    if !(1..=4).contains(&max_arity) {
        return Err("--max-arity must be 1..4");
    }
    if max_nodes == 0 {
        return Err("--max-nodes must be positive");
    }
    let mut arena = Arena::new(max_nodes);
    let mut buckets = vec![vec![Vec::new(); max_cost]; max_arity + 2];
    for k in 1..=max_cost {
        for arity in 1..=max_arity {
            for &body in &buckets[arity][k - 1] {
                arena.define(Definition::Direct { arity, body })?;
            }
            for b in 1..k - 1 {
                for &base in &buckets[arity - 1][b] {
                    for &step in &buckets[arity + 1][k - 1 - b] {
                        arena.define(Definition::Recursive { arity, base, step })?;
                    }
                }
            }
        }
        if k < max_cost {
            populate(&mut arena, &mut buckets, k)?;
        }
    }
    Ok(arena)
}

fn populate(arena: &mut Arena, buckets: &mut Buckets, k: usize) -> Result<(), &'static str> {
    for (width, row) in buckets.iter_mut().enumerate() {
        let mut out = Vec::new();
        if k == 1 {
            out.push(arena.intern(Expr::Zero)?);
            for j in 0..width {
                out.push(arena.intern(Expr::Var(j))?);
            }
        } else {
            for &child in &row[k - 1] {
                out.push(arena.intern(Expr::Succ(child))?);
            }
            for f in arena.ids() {
                let d = arena.cost(f);
                // Costs are nondecreasing and arity is at least one.
                if d + 2 > k {
                    break;
                }
                let m = arena.definition(f).arity();
                if k < 1 + d + m {
                    continue;
                }
                for split in splits(k - 1 - d, m) {
                    let factors: Vec<_> = split.iter().map(|&cost| row[cost].as_slice()).collect();
                    product(arena, f, &factors, &mut Vec::with_capacity(m), &mut out)?;
                }
            }
        }
        row[k] = out;
    }
    Ok(())
}

// Only the small lists of costs are materialized. Argument tuples are streamed.
fn splits(total: usize, parts: usize) -> Vec<Vec<usize>> {
    if total < parts {
        return Vec::new();
    }
    if parts == 1 {
        return vec![vec![total]];
    }
    let mut out = Vec::new();
    for first in 1..=total - parts + 1 {
        for mut rest in splits(total - first, parts - 1) {
            rest.insert(0, first);
            out.push(rest);
        }
    }
    out
}

fn product(
    arena: &mut Arena,
    f: FuncId,
    factors: &[&[ExprId]],
    args: &mut Vec<ExprId>,
    out: &mut Vec<ExprId>,
) -> Result<(), &'static str> {
    if let Some((choices, rest)) = factors.split_first() {
        for &arg in *choices {
            args.push(arg);
            product(arena, f, rest, args, out)?;
            args.pop();
        }
    } else {
        out.push(arena.intern(Expr::Call(f, args.as_slice().into()))?);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    #[test]
    fn order_and_uniqueness() {
        assert_eq!(
            splits(5, 3),
            [
                vec![1, 1, 3],
                vec![1, 2, 2],
                vec![1, 3, 1],
                vec![2, 1, 2],
                vec![2, 2, 1],
                vec![3, 1, 1]
            ]
        );
        assert!(splits(2, 3).is_empty());
        let mut a = enumerate(6, 2, 10000).unwrap();
        let mut buckets = vec![vec![vec![]; 6]; 4];
        for k in 1..6 {
            populate(&mut a, &mut buckets, k).unwrap();
        }
        for row in &buckets {
            let mut seen = HashSet::new();
            assert!(row.iter().flatten().all(|&id| seen.insert(id)));
        }
        let f = a.ids().find(|&id| a.render(id) == "(def 2 $0)").unwrap();
        let vars = &buckets[2][1];
        let calls: Vec<_> = buckets[2][5]
            .iter()
            .filter_map(|&id| match a.expr(id) {
                Expr::Call(g, args) if *g == f => Some(args.as_ref()),
                _ => None,
            })
            .collect();
        assert_eq!(calls.len(), 9);
        for (i, args) in calls.iter().enumerate() {
            assert_eq!(**args, [vars[i / 3], vars[i % 3]]);
        }
    }
}
