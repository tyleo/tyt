use crate::{
    JudgeScores, JudgeStatsOptions, Result, RoundDirs, SeededRng, bootstrap_interval,
    dependencies::Dependencies, harness_dir, load_prompts, mean, read_json, sign_flip_p,
    trial_error, trials_root,
};
use serde_json::Value;
use std::collections::HashMap;

/// The sign-flip draws.
const DRAWS: usize = 100_000;

/// Unblinds a round's judge rankings and compares two arms prompt by prompt
/// with a sign-flip permutation test and a bootstrap interval.
pub fn judge_stats(dependencies: &impl Dependencies, options: &JudgeStatsOptions) -> Result<()> {
    let deps = dependencies;
    let dirs = RoundDirs {
        root: trials_root(deps)?,
        round: options.round.clone(),
    };
    let runs_dir = dirs.runs_dir();
    let listed = |option: &Option<String>| {
        option.as_ref().map(|sources| {
            sources
                .split(',')
                .map(|s| s.trim().to_string())
                .collect::<Vec<_>>()
        })
    };
    let mut out = String::new();
    let mut scores = Vec::new();
    let (mut stable, mut pairs) = (0, 0);
    let (mut arm_a, mut arm_b) = (Vec::new(), Vec::new());

    for prompt in load_prompts(deps, &harness_dir(deps)?)? {
        let folder = runs_dir.join(&prompt.dir);
        let order_path = folder.join("judge-order.json");
        let Value::Object(labeled) = read_json(deps, &order_path)? else {
            return Err(trial_error(format!(
                "{} maps no labels",
                order_path.display()
            )));
        };
        let mut order: HashMap<String, String> = HashMap::new();

        for (label, name) in labeled {
            let Value::String(name) = name else {
                return Err(trial_error(format!(
                    "{} gives label {label} no source name",
                    order_path.display()
                )));
            };
            order.insert(label, name);
        }
        let judge = folder.join("judge");
        let mut verdict_files: Vec<String> = if deps.stat(&judge)?.is_some_and(|stat| stat.is_dir) {
            deps.list_dir(&judge)?
                .into_iter()
                .filter(|name| name.starts_with("verdict-") && name.ends_with(".json"))
                .collect()
        } else {
            Vec::new()
        };
        verdict_files.sort();

        if verdict_files.is_empty() {
            return Err(trial_error(format!(
                "{} holds no verdicts",
                folder.display()
            )));
        }

        let mut ranks = Vec::new();

        for file in verdict_files {
            let verdict = read_json(deps, &judge.join(&file))?;
            let labeled = verdict
                .get("ranks")
                .and_then(Value::as_object)
                .ok_or_else(|| trial_error(format!("{file} holds no ranks")))?;
            let mut rank = HashMap::new();

            for (label, value) in labeled {
                let name = order
                    .get(label)
                    .ok_or_else(|| trial_error(format!("{file} ranks an unknown label {label}")))?;
                let value = value
                    .as_f64()
                    .ok_or_else(|| trial_error(format!("{file} ranks {label} with no number")))?;
                rank.insert(name.clone(), value);
            }

            ranks.push(rank);
        }

        let mut names: Vec<String> = order.values().cloned().collect();
        names.sort();
        arm_b = listed(&options.arm_b)
            .unwrap_or_else(|| names.iter().filter(|n| n.ends_with('2')).cloned().collect());
        arm_a = listed(&options.arm_a).unwrap_or_else(|| {
            names
                .iter()
                .filter(|n| !arm_b.contains(n))
                .cloned()
                .collect()
        });

        for name in arm_a.iter().chain(&arm_b) {
            if !names.contains(name) {
                return Err(trial_error(format!("{} has no source {name}", prompt.dir)));
            }
        }

        let prompt_scores = JudgeScores::new(&ranks, &names, &arm_a, &arm_b)?;
        stable += prompt_scores.stable;
        pairs += prompt_scores.pairs;
        scores.push(prompt_scores.score);

        let means: Vec<String> = prompt_scores
            .means
            .iter()
            .map(|(name, mean)| format!("{name} {mean:.2}"))
            .collect();
        out.push_str(&format!(
            "{:<14} {:+.2}  {}\n",
            prompt.dir,
            prompt_scores.score,
            means.join("  ")
        ));
    }

    if scores.is_empty() || pairs == 0 {
        return Err(trial_error("the round judged no source pairs"));
    }

    let mut rng = SeededRng::new(0);
    let observed = mean(&scores);
    let p = sign_flip_p(&scores, DRAWS, &mut rng);
    let (low, high) = bootstrap_interval(&scores, DRAWS / 10, &mut rng);
    let count = |test: fn(f64) -> bool| scores.iter().filter(|v| test(**v)).count();

    out.push_str(&format!(
        "\narm A {}; arm B {}\n",
        arm_a.join(", "),
        arm_b.join(", ")
    ));
    out.push_str(&format!(
        "arm B better on {}, worse on {}, even on {} of {} prompts\n",
        count(|v| v > 0.0),
        count(|v| v < 0.0),
        count(|v| v == 0.0),
        scores.len()
    ));
    out.push_str(&format!(
        "mean score {observed:+.3}, 95% interval [{low:+.3}, {high:+.3}], permutation p = {p:.3}\n"
    ));
    out.push_str(&format!(
        "stability: {stable} of {pairs} source pairs held their order across every judging ({:.0}%)\n",
        stable as f64 / pairs as f64 * 100.0
    ));

    Ok(deps.write_stdout(out.as_bytes())?)
}
