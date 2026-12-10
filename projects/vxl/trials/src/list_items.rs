use crate::{
    Result, RoundDirs, analysis_items, dependencies::Dependencies, harness_dir, load_prompts,
    plain_text, trial_error, trials_root,
};

/// Prints every item a round's analyses recorded, each with the id a finding's
/// evidence uses, for the prompts numbered `range` or all of them.
pub fn list_items(
    dependencies: &impl Dependencies,
    round: Option<&str>,
    range: Option<(usize, usize)>,
) -> Result<()> {
    let deps = dependencies;
    let dirs = RoundDirs {
        root: trials_root(deps)?,
        round: round.map(String::from),
    };
    let prompts = load_prompts(deps, &harness_dir(deps)?)?;
    let (first, last) = range.unwrap_or((1, prompts.len()));

    if first < 1 || first > last || last > prompts.len() {
        return Err(trial_error(format!(
            "prompts {first} to {last} fall outside 1 to {}",
            prompts.len()
        )));
    }

    let mut out = String::new();

    for (id, item) in analysis_items(deps, &dirs.runs_dir(), &prompts[first - 1..last])? {
        out.push_str(&format!(
            "[{id}] ({}) {}\n",
            item.field,
            plain_text(&item.text)
        ));
    }

    Ok(deps.write_stdout(out.as_bytes())?)
}
