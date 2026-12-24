//! Settings come from one versioned file, which each run copies to its output.
use super::Result;
use std::collections::HashMap;

pub const TEXT: &str = include_str!("plan.tsv");

#[derive(Clone)]
pub struct Plan {
    pub frozen: bool,
    pub suite_max_cost: usize,
    pub observation_max: usize,
    pub observation_fuel: u64,
    pub min_outputs: usize,
    pub operations: usize,
    pub term_size: usize,
    pub pool_max: u64,
    pub screen_max: u64,
    pub fuel: u64,
    pub pair_limit: usize,
    pub seeds: u64,
    pub budget: usize,
    pub goal_limit: usize,
    pub candidate_limit: usize,
    pub min_candidates: usize,
    pub min_largest: usize,
    pub window: usize,
    pub overlap: usize,
    pub match_min: usize,
    pub match_max: usize,
    pub training: usize,
}

impl Plan {
    pub fn load() -> Result<Self> {
        let map: HashMap<_, _> = TEXT.lines().filter_map(|l| l.split_once('\t')).collect();
        let n = |key: &str| -> Result<usize> {
            Ok(map
                .get(key)
                .ok_or_else(|| format!("missing setting {key}"))?
                .parse()?)
        };
        let plan = Self {
            frozen: map.get("frozen") == Some(&"true"),
            suite_max_cost: n("suite_max_cost")?,
            observation_max: n("suite_observation_max")?,
            observation_fuel: n("suite_observation_fuel")? as u64,
            min_outputs: n("suite_min_distinct_outputs")?,
            operations: n("suite_operations")?,
            term_size: n("term_max_size")?,
            pool_max: n("pool_max")? as u64,
            screen_max: n("screen_max")? as u64,
            fuel: n("fuel")? as u64,
            pair_limit: n("raw_pair_limit")?,
            seeds: n("seeds")? as u64,
            budget: n("expansions_per_arm")?,
            goal_limit: n("expansions_per_goal")?,
            candidate_limit: n("candidates_per_arm")?,
            min_candidates: n("calibration_min_candidates")?,
            min_largest: n("largest_size_min_candidates")?,
            window: n("overlap_window")?,
            overlap: n("overlap_limit")?,
            match_min: n("template_match_min_percent")?,
            match_max: n("template_match_max_percent")?,
            training: n("training_expansions")?,
        };
        if plan.goal_limit != super::search::PER_GOAL {
            return Err("goal limit differs from Experiment 04".into());
        }
        Ok(plan)
    }
}
