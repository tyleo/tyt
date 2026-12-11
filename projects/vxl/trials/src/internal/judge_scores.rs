use crate::{Result, mean, trial_error};
use std::{
    cmp::Ordering,
    collections::{BTreeMap, HashMap, HashSet},
};

/// How one prompt's judgings rank two arms.
#[derive(Clone, Debug, PartialEq)]
pub struct JudgeScores {
    /// Each source's mean rank, by name.
    pub means: BTreeMap<String, f64>,

    /// Arm A's mean rank minus arm B's. A positive score favors arm B.
    pub score: f64,

    /// The source pairs whose order held across every judging.
    pub stable: usize,

    /// The source pairs.
    pub pairs: usize,
}

impl JudgeScores {
    /// Scores the judgings `ranks`, each source's rank by name, with arm A's
    /// and arm B's sources.
    pub fn new(
        ranks: &[HashMap<String, f64>],
        names: &[String],
        arm_a: &[String],
        arm_b: &[String],
    ) -> Result<JudgeScores> {
        let mut means = BTreeMap::new();

        for name in names {
            let values: Result<Vec<f64>> = ranks
                .iter()
                .map(|rank| {
                    rank.get(name)
                        .copied()
                        .ok_or_else(|| trial_error(format!("a judging ranks no {name}")))
                })
                .collect();
            means.insert(name.clone(), mean(&values?));
        }

        let arm_mean = |arm: &[String]| -> f64 {
            let values: Vec<f64> = arm.iter().map(|name| means[name]).collect();
            mean(&values)
        };
        let score = arm_mean(arm_a) - arm_mean(arm_b);
        let (mut stable, mut pairs) = (0, 0);

        for (i, x) in names.iter().enumerate() {
            for y in &names[i + 1..] {
                pairs += 1;
                let orders: HashSet<Option<Ordering>> = ranks
                    .iter()
                    .map(|rank| rank[x].partial_cmp(&rank[y]))
                    .collect();

                if orders.len() == 1 {
                    stable += 1;
                }
            }
        }

        Ok(JudgeScores {
            means,
            score,
            stable,
            pairs,
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::JudgeScores;
    use std::collections::HashMap;

    fn ranks(pairs: &[(&str, f64)]) -> HashMap<String, f64> {
        pairs
            .iter()
            .map(|(name, rank)| (name.to_string(), *rank))
            .collect()
    }

    #[test]
    fn a_positive_score_favors_arm_b() {
        let judgings = [
            ranks(&[("run 1", 2.0), ("run 2", 1.0)]),
            ranks(&[("run 1", 2.0), ("run 2", 1.0)]),
        ];
        let names = ["run 1".to_string(), "run 2".to_string()];
        let scores = JudgeScores::new(&judgings, &names, &names[..1], &names[1..]).unwrap();

        assert_eq!(scores.score, 1.0);
        assert_eq!((scores.stable, scores.pairs), (1, 1));
    }

    #[test]
    fn a_flipped_order_is_unstable() {
        let judgings = [
            ranks(&[("run 1", 1.0), ("run 2", 2.0)]),
            ranks(&[("run 1", 2.0), ("run 2", 1.0)]),
        ];
        let names = ["run 1".to_string(), "run 2".to_string()];
        let scores = JudgeScores::new(&judgings, &names, &names[..1], &names[1..]).unwrap();

        assert_eq!(scores.score, 0.0);
        assert_eq!(scores.stable, 0);
    }
}
