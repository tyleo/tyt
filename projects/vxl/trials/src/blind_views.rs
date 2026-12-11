use crate::{
    BlindViewsOptions, Result, RoundDirs, dependencies::Dependencies, find_prompt, harness_dir,
    load_prompts, report_models, run_checked, trial_error,
};
use serde_json::{Map, Value};
use std::{ffi::OsString, path::Path};

/// Renders the final models of a prompt's runs under neutral labels for a
/// judge that ranks them without knowing which run made which, and writes
/// `judge-order.json`. Prints the files by label.
pub fn blind_views(dependencies: &impl Dependencies, options: &BlindViewsOptions) -> Result<()> {
    let deps = dependencies;
    let dirs = RoundDirs::open(deps, options.round.as_deref())?;
    let reference = options
        .reference
        .as_deref()
        .map(|round| RoundDirs::open(deps, Some(round)))
        .transpose()?;

    // Each source picks its round's dirs, its run, and the name the rankings
    // give it.
    let mut sources = Vec::new();

    for source in options.order.split(',') {
        sources.push(match (source, &reference) {
            ("1", _) => (&dirs, 1, "run 1"),

            ("2", _) => (&dirs, 2, "run 2"),

            ("r1", Some(reference)) => (reference, 1, "reference 1"),

            ("r2", Some(reference)) => (reference, 2, "reference 2"),

            ("r1" | "r2", None) => {
                return Err(trial_error(format!("source {source} takes --reference")));
            }

            _ => {
                return Err(trial_error(format!(
                    "{source} is no source; use 1, 2, r1, or r2"
                )));
            }
        });
    }

    let prompts = load_prompts(deps, &harness_dir(deps)?)?;
    let prompt = find_prompt(&prompts, &options.directory)?;
    let record = dirs.runs_dir().join(&options.directory);
    let out = record.join("judge");
    deps.remove_all(&out)?;
    deps.create_dir_all(&out)?;

    let mut labels = Map::new();
    let mut listing = String::new();

    for (label, (source_dirs, run, name)) in ('A'..='Z').zip(sources) {
        let folder = source_dirs.slot_dir(&prompt.run(run));
        labels.insert(label.to_string(), name.into());

        let kept = out.join("models").join(label.to_string());
        deps.create_dir_all(&kept)?;
        let mut files = Vec::new();
        let mut stems = Vec::new();

        for stem in report_models(deps, &folder)? {
            if deps.stat(&folder.join(format!("{stem}.voxj")))?.is_some() {
                stems.push(stem);
            }
        }

        for (index, stem) in stems.iter().enumerate() {
            let name = format!("{label}-sheet-{}", index + 1);

            for suffix in [".ts", "-report.txt"] {
                let from = folder.join(format!("{stem}{suffix}"));

                if deps.stat(&from)?.is_some() {
                    deps.copy_file(&from, &kept.join(format!("model-{}{suffix}", index + 1)))?;
                }
            }

            let model = kept.join(format!("model-{}.voxj", index + 1));
            deps.copy_file(&folder.join(format!("{stem}.voxj")), &model)?;
            run_checked(
                deps,
                Path::new("vxl"),
                &[
                    OsString::from("object"),
                    "render".into(),
                    model.into(),
                    "--profile".into(),
                    "review".into(),
                    "--to".into(),
                    "png".into(),
                    "--file-stem".into(),
                    name.clone().into(),
                ],
            )?;
            deps.rename(
                &kept.join(format!("{name}.png")),
                &out.join(format!("{name}.png")),
            )?;
            files.push(
                out.join(format!("{name}.png"))
                    .to_string_lossy()
                    .into_owned(),
            );
        }

        let shown = if files.is_empty() {
            "no model".into()
        } else {
            files.join(", ")
        };
        listing.push_str(&format!("{label}: {shown}\n"));
    }

    if prompt.shots.is_empty() {
        deps.remove_all(&out.join("models"))?;
    }

    deps.write_file(
        &record.join("judge-order.json"),
        Value::Object(labels).to_string().as_bytes(),
    )?;

    Ok(deps.write_stdout(listing.as_bytes())?)
}
