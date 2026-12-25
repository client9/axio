//! Version 2 settings.
use crate::search::Fail;
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct Settings {
    pub frozen: bool,
    pub rounds: usize,
    pub budget: usize,
    pub keep: usize,
    pub candidates: usize,
    pub second: usize,
    /// A trial gets the definitions needed to complete this much less cost.
    pub gap: usize,
    pub grid: u64,
    pub fuel: u64,
    pub checks: [u64; 3],
    pub landmark_fuel: u64,
    pub random_arms: usize,
    pub exceed: usize,
    pub random_seed: u64,
    pub needed: usize,
    pub follow_up: usize,
}

impl Settings {
    pub fn parse(text: &str, changes: &[&str]) -> Result<Self, Fail> {
        let mut map = HashMap::new();
        for line in text.lines().skip(1) {
            let (key, value) = line.split_once('\t').ok_or("bad settings line")?;
            if map.insert(key, value).is_some() {
                return Err("repeated setting".into());
            }
        }
        for change in changes {
            let (key, value) = change.split_once('=').ok_or("expected key=value")?;
            *map.get_mut(key).ok_or("unknown setting")? = value;
        }
        let n = |key: &str| -> Result<u64, Fail> {
            Ok(map.get(key).ok_or(format!("missing {key}"))?.parse()?)
        };
        let size = |key: &str| -> Result<usize, Fail> { Ok(n(key)? as usize) };
        Ok(Self {
            frozen: map.get("frozen") == Some(&"true"),
            rounds: size("rounds")?,
            budget: size("definitions_per_round")?,
            keep: size("kept_per_round")?,
            candidates: size("candidates")?,
            second: size("second_pick_candidates")?,
            gap: size("trial_cost_gap")?,
            grid: n("grid_max")?,
            fuel: n("fuel")?,
            checks: [
                n("basic_check_max")?,
                n("unary_landmark_check_max")?,
                n("binary_landmark_check_max")?,
            ],
            landmark_fuel: n("landmark_fuel")?,
            random_arms: size("random_arms")?,
            exceed: size("random_arms_to_exceed")?,
            random_seed: n("random_seed_first")?,
            needed: size("landmarks_needed")?,
            follow_up: size("follow_up_factor")?,
        })
    }
}
