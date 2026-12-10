use crate::{
    METRIC_NAMES, Result, SeededRng, bootstrap_interval, dependencies::Dependencies, harness_dir,
    load_prompts, mean, measure_run, sign_flip_p, trial_error, trials_root,
};
use std::collections::{BTreeMap, HashMap};

/// The sign-flip draws.
const DRAWS: usize = 20_000;

/// One run's key: arm, prompt directory, round, and slot.
type RunKey = (String, String, String, String);

/// Measures each run's cost, time, and errors from its transcript and files
/// and compares two arms prompt by prompt. Each spec reads
/// `<round>:<slot>=<arm>`, with `live` for the live round. `runs` prints every
/// run's metrics first.
pub fn process_metrics(
    dependencies: &impl Dependencies,
    specs: &[String],
    print_runs: bool,
) -> Result<()> {
    let deps = dependencies;
    let root = trials_root(deps)?;
    let prompts = load_prompts(deps, &harness_dir(deps)?)?;
    let mut arms: BTreeMap<&str, Vec<(String, String)>> =
        BTreeMap::from([("A", vec![]), ("B", vec![])]);

    for spec in specs {
        let parsed = spec.rsplit_once('=').and_then(|(slot, arm)| {
            let (round, slot) = slot.rsplit_once(':')?;
            let valid = !round.is_empty() && matches!(slot, "1" | "2") && matches!(arm, "A" | "B");

            valid.then(|| (round.to_string(), slot.to_string(), arm))
        });
        let Some((round, slot, arm)) = parsed else {
            return Err(trial_error(format!(
                "{spec} is no <round>:<slot>=<arm> spec"
            )));
        };
        arms.get_mut(arm)
            .expect("A and B are listed")
            .push((round, slot));
    }

    if arms.values().any(Vec::is_empty) {
        return Err(trial_error("each arm takes at least one spec"));
    }

    let mut runs: BTreeMap<RunKey, HashMap<&'static str, f64>> = BTreeMap::new();

    for (arm, specs) in &arms {
        for (round, slot) in specs {
            for prompt in &prompts {
                let run = if slot == "1" {
                    prompt.dir.clone()
                } else {
                    format!("{}-2", prompt.dir)
                };
                let (record, slot_dir) = if round == "live" {
                    (root.join("_runs").join(&run), root.join(&run))
                } else {
                    let base = root.join("rounds").join(round);
                    (base.join("runs").join(&run), base.join("slots").join(&run))
                };
                runs.insert(
                    (
                        arm.to_string(),
                        prompt.dir.clone(),
                        round.clone(),
                        slot.clone(),
                    ),
                    measure_run(deps, &record, &slot_dir)?,
                );
            }
        }
    }

    let mut out = String::new();

    if print_runs {
        let keys: Vec<String> = METRIC_NAMES
            .iter()
            .map(|(key, _)| format!("{key:>11}"))
            .collect();
        out.push_str(&format!(
            "arm prompt         round:slot  {}\n",
            keys.join(" ")
        ));

        for ((arm, dir, round, slot), metrics) in &runs {
            let tail: String = round
                .chars()
                .rev()
                .take(12)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            let values: Vec<String> = METRIC_NAMES
                .iter()
                .map(|(key, _)| format!("{:11.2}", metrics[key]))
                .collect();
            out.push_str(&format!(
                "{arm}   {dir:<14} {tail}:{slot}  {}\n",
                values.join(" ")
            ));
        }

        out.push('\n');
    }

    let specs = |arm: &str| {
        arms[arm]
            .iter()
            .map(|(round, slot)| format!("{round}:{slot}"))
            .collect::<Vec<_>>()
            .join(" ")
    };
    out.push_str(&format!("arm A {}; arm B {}\n", specs("A"), specs("B")));
    out.push_str(&format!(
        "{:<38} {:>9} {:>9} {:>9} {:>20} {:>6}\n",
        "metric", "A mean", "B mean", "B - A", "95% interval", "p"
    ));

    let mut rng = SeededRng::new(0);

    for (key, label) in METRIC_NAMES {
        let per_prompt = |arm: &str| -> Vec<f64> {
            prompts
                .iter()
                .map(|prompt| {
                    let values: Vec<f64> = runs
                        .iter()
                        .filter(|((a, dir, _, _), _)| a == arm && *dir == prompt.dir)
                        .map(|(_, metrics)| metrics[key])
                        .collect();
                    mean(&values)
                })
                .collect()
        };
        let (a, b) = (per_prompt("A"), per_prompt("B"));
        let diffs: Vec<f64> = a.iter().zip(&b).map(|(a, b)| b - a).collect();
        let (low, high) = bootstrap_interval(&diffs, DRAWS / 10, &mut rng);
        let p = if diffs.iter().any(|d| *d != 0.0) {
            sign_flip_p(&diffs, DRAWS, &mut rng)
        } else {
            1.0
        };
        let interval = format!("[{low:+.2}, {high:+.2}]");
        out.push_str(&format!(
            "{label:<38} {:9.2} {:9.2} {:+9.2} {interval:>20} {p:6.3}\n",
            mean(&a),
            mean(&b),
            mean(&diffs)
        ));
    }

    Ok(deps.write_stdout(out.as_bytes())?)
}
