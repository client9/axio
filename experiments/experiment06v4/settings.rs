//! Version 4 settings. Field names match version 2, whose modules are reused. Pool and suite rules still come from version 1.
use super::Result;
use std::collections::HashMap;

pub const TEXT: &str = include_str!("plan.tsv");

#[derive(Clone)]
pub struct Settings {
    pub frozen: bool,
    pub shared: usize,
    /// The first budget tried. Each suite replaces it with its own.
    pub measured: usize,
    pub candidates: usize,
    pub quota: usize,
    pub within: u64,
    /// First seed and number of runs.
    pub learned: (u64, u64),
    pub random: (u64, u64),
    pub frequent: (u64, u64),
    pub exceed: usize,
    pub largest: usize,
    pub matched: (usize, usize),
    pub windows: [usize; 2],
    pub overlap: usize,
    pub min_taken: usize,
    pub median_taken: usize,
    pub max_measured: usize,
    pub training: usize,
    /// First-pass candidates of matched shapes that a suite must offer.
    pub supply: usize,
}

impl Settings {
    pub fn load() -> Result<Self> {
        let map: HashMap<_, _> = TEXT.lines().filter_map(|l| l.split_once('\t')).collect();
        let n = |key: &str| -> Result<usize> {
            Ok(map
                .get(key)
                .ok_or_else(|| format!("missing setting {key}"))?
                .parse()?)
        };
        let runs = |kind: &str| -> Result<(u64, u64)> {
            Ok((
                n(&format!("seed_{kind}"))? as u64,
                n(&format!("runs_{kind}"))? as u64,
            ))
        };
        Ok(Self {
            frozen: map.get("frozen") == Some(&"true"),
            shared: n("shared_expansions")?,
            measured: n("measured_expansions_first")?,
            candidates: n("candidates_per_stage")?,
            quota: n("candidates_per_shape_and_pass")?,
            within: n("seed_within_shapes")? as u64,
            learned: runs("learned")?,
            random: runs("random")?,
            frequent: runs("frequent")?,
            exceed: n("random_arms_to_exceed")?,
            largest: n("largest_size_candidates")?,
            matched: (
                n("matched_shapes_min_percent")?,
                n("matched_shapes_max_percent")?,
            ),
            windows: [n("overlap_window_small")?, n("overlap_window_large")?],
            overlap: n("overlap_max_percent")?,
            min_taken: n("equal_candidate_window")?,
            median_taken: n("random_min_median_candidates")?,
            max_measured: n("measured_expansions_last")?,
            training: n("training_expansions")?,
            supply: n("matched_first_pass_min_candidates")?,
        })
    }
}
