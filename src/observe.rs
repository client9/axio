use crate::{Arena, EvalError, FuncId};
use std::collections::HashMap;

#[derive(Debug)]
pub struct Failure {
    pub input: Vec<u64>,
    pub reason: EvalError,
}

#[derive(Debug)]
pub struct Group {
    pub id: FuncId,
    pub arity: usize,
    pub outputs: Vec<u64>,
    pub member_count: usize,
}

#[derive(Debug)]
pub struct Observations {
    /// Indexed by function ID. Each success stores the first matching function ID.
    pub membership: Vec<Result<FuncId, Failure>>,
    pub groups: Vec<Group>,
}

fn tuple_count(side: usize, n: usize) -> Result<usize, String> {
    side.checked_pow(u32::try_from(n).map_err(|_| "arity overflow")?)
        .ok_or_else(|| "grid size overflow".into())
}

pub(crate) fn validate_grid(sample_max: usize, fuel: u64, limit: u64) -> Result<(), &'static str> {
    if sample_max > 15 {
        return Err("--sample-max must be 0..15");
    }
    if fuel == 0 {
        return Err("--fuel must be positive");
    }
    if limit == 0 {
        return Err("--max-observation-bytes must be positive");
    }
    Ok(())
}

/// Group completed definitions by arity and the entire ordered output vector.
/// The byte limit budgets one u64 per input tuple per definition.
pub fn observe(
    arena: &Arena,
    sample_max: usize,
    fuel: u64,
    limit: u64,
) -> Result<Observations, String> {
    validate_grid(sample_max, fuel, limit)?;
    let side = sample_max + 1;
    let mut bytes = 0u64;
    for id in arena.ids() {
        let count = tuple_count(side, arena.definition(id).arity())?;
        let size = u64::try_from(count)
            .map_err(|_| "grid size overflow")?
            .checked_mul(8)
            .ok_or("byte size overflow")?;
        bytes = bytes.checked_add(size).ok_or("byte size overflow")?;
    }
    if bytes > limit {
        return Err(format!(
            "estimated {bytes} observation bytes exceed limit {limit}"
        ));
    }

    let mut membership = Vec::with_capacity(arena.ids().len());
    let mut index = HashMap::new();
    for id in arena.ids() {
        let arity = arena.definition(id).arity();
        let count = tuple_count(side, arity)?;
        let result = sample(arena, id, arity, side, count, fuel).map(|outputs| {
            let (first, members) = index.entry((arity, outputs)).or_insert((id, 0));
            *members += 1;
            *first
        });
        membership.push(result);
    }
    let mut groups: Vec<_> = index
        .into_iter()
        .map(|((arity, outputs), (id, member_count))| Group {
            id,
            arity,
            outputs,
            member_count,
        })
        .collect();
    groups.sort_unstable_by_key(|g| g.id);
    Ok(Observations { membership, groups })
}

fn sample(
    arena: &Arena,
    id: FuncId,
    arity: usize,
    side: usize,
    count: usize,
    fuel: u64,
) -> Result<Vec<u64>, Failure> {
    let mut input = vec![0; arity];
    let mut outputs = Vec::with_capacity(count);
    for _ in 0..count {
        match arena.eval(id, &input, fuel) {
            Ok(value) => outputs.push(value),
            Err(reason) => return Err(Failure { input, reason }),
        }
        for digit in input.iter_mut().rev() {
            *digit += 1;
            if *digit < side as u64 {
                break;
            }
            *digit = 0;
        }
    }
    Ok(outputs)
}
