//! Label-free vocabulary selection shared by Experiments 02 and 03.
use crate::{enumerate, enumerate_with_reuse, observe, Arena, FuncId, Observations};
use std::collections::HashSet;

/// First representative of each completed group, with its distinct output count.
pub fn shortlist(a: &Arena, obs: &Observations, max_cost: usize) -> Vec<(FuncId, usize)> {
    obs.groups
        .iter()
        .filter(|g| a.cost(g.id) <= max_cost)
        .map(|g| (g.id, g.outputs.iter().collect::<HashSet<_>>().len()))
        .collect()
}

pub fn diversity_winner(candidates: &[(FuncId, usize)]) -> (FuncId, usize) {
    *candidates
        .iter()
        .max_by_key(|&&(id, n)| (n, std::cmp::Reverse(id)))
        .expect("empty vocabulary")
}

fn complete(a: &Arena) -> Result<Observations, String> {
    let obs = observe(a, 5, 10_000, 268_435_456)?;
    if obs.membership.iter().any(Result::is_err) {
        return Err("incomplete selection grid".into());
    }
    Ok(obs)
}

pub fn second_round(
    winner: FuncId,
    threshold: usize,
) -> Result<(Arena, Vec<(FuncId, usize)>), String> {
    let stage = enumerate_with_reuse(&[(4, &[winner])], 6, usize::MAX)?;
    let obs = complete(&stage)?;
    let next = shortlist(&stage, &obs, 6)
        .into_iter()
        .filter(|&(_, n)| n > threshold)
        .collect();
    Ok((stage, next))
}

/// The first selection depends only on groups first seen through cost four.
/// Later layers cannot change those representatives or their output ranges.
pub fn frozen_vocabulary(pilot: bool) -> Result<(Arena, Vec<FuncId>), String> {
    let seed = enumerate(4, 2, 1_000_000)?;
    let (winner, threshold) = diversity_winner(&shortlist(&seed, &complete(&seed)?, 4));
    if pilot {
        return Ok((seed, vec![winner]));
    }
    let (stage, next) = second_round(winner, threshold)?;
    let mut ids = vec![winner];
    ids.extend(next.into_iter().map(|(id, _)| id));
    ids.sort_unstable();
    Ok((stage, ids))
}
