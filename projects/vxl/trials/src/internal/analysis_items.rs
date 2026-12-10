use crate::{
    AnalysisItem, Result, TrialPrompt, analysis_entries, dependencies::Dependencies, json_field,
    plain_text, read_json, trial_error,
};
use serde_json::Value;
use std::path::Path;

/// A run's fields, by the letter an item id gives them.
const RUN_FIELDS: [(&str, &str); 6] = [
    ("c", "flatColors"),
    ("f", "failures"),
    ("o", "operationsLacked"),
    ("r", "reportDataLacked"),
    ("s", "skillMisses"),
    ("w", "workarounds"),
];

/// A prompt's fields, by the letter an item id gives them.
const PROMPT_FIELDS: [(&str, &str); 2] = [("k", "comparison"), ("x", "stressFindings")];

/// The items the analyses of `prompts` in `runs_dir` recorded, each beside its
/// id: `<prompt>.<run>.<letter><index>` for a run's item and
/// `<prompt>.<letter><index>` for a prompt's.
pub fn analysis_items(
    dependencies: &impl Dependencies,
    runs_dir: &Path,
    prompts: &[TrialPrompt],
) -> Result<Vec<(String, AnalysisItem)>> {
    let mut found = Vec::new();

    for prompt in prompts {
        let path = runs_dir.join(&prompt.dir).join("analysis.json");
        let analysis = read_json(dependencies, &path)?;
        let context = path.display().to_string();

        for run in runs_of(&analysis, &context)? {
            let number = json_field(run, "run", &context)?;

            for (letter, field) in RUN_FIELDS {
                for (index, text) in analysis_entries(json_field(run, field, &context)?)
                    .into_iter()
                    .enumerate()
                {
                    found.push((
                        format!("{}.{}.{letter}{index}", prompt.num, plain_text(number)),
                        AnalysisItem {
                            num: prompt.num,
                            run: Some(number.clone()),
                            field,
                            text,
                        },
                    ));
                }
            }
        }

        for (letter, field) in PROMPT_FIELDS {
            for (index, text) in analysis_entries(json_field(&analysis, field, &context)?)
                .into_iter()
                .enumerate()
            {
                found.push((
                    format!("{}.{letter}{index}", prompt.num),
                    AnalysisItem {
                        num: prompt.num,
                        run: None,
                        field,
                        text,
                    },
                ));
            }
        }
    }

    Ok(found)
}

/// The analysis's runs.
fn runs_of<'a>(analysis: &'a Value, context: &str) -> Result<&'a Vec<Value>> {
    json_field(analysis, "runs", context)?
        .as_array()
        .ok_or_else(|| trial_error(format!("{context} holds no list of runs")))
}
