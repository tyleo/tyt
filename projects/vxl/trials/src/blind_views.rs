use crate::{
    BlindViewsOptions, Result, RoundDirs, dependencies::Dependencies, find_prompt, harness_dir,
    load_prompts, report_models, run_checked, trial_error, trials_root,
};
use serde_json::{Map, Value};
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

/// Renders the final models of a prompt's runs under neutral labels for a
/// judge that ranks them without knowing which run made which, and writes
/// `judge-order.json`. Prints the files by label.
pub fn blind_views(dependencies: &impl Dependencies, options: &BlindViewsOptions) -> Result<()> {
    let deps = dependencies;
    let root = trials_root(deps)?;
    let dirs = RoundDirs::open(deps, options.round.as_deref())?;
    let order: Vec<&str> = options.order.split(',').collect();

    if let Some(reference) = &options.reference {
        RoundDirs::open(deps, Some(reference))?;
    }

    for source in &order {
        if source_name(source).is_none() {
            return Err(trial_error(format!(
                "{source} is no source; use 1, 2, r1, or r2"
            )));
        }

        if source.starts_with('r') && options.reference.is_none() {
            return Err(trial_error(format!("source {source} takes --reference")));
        }
    }

    let prompts = load_prompts(deps, &harness_dir(deps)?)?;
    let prompt = find_prompt(&prompts, &options.directory)?;
    let record = dirs.runs_dir().join(&options.directory);
    let out = record.join("judge");
    deps.remove_all(&out)?;
    deps.create_dir_all(&out)?;

    let mut labels = Map::new();
    let mut listing = String::new();

    for (label, source) in ('A'..='Z').zip(&order) {
        let folder = slot(
            &root,
            &dirs,
            options.reference.as_deref(),
            &options.directory,
            source,
        );
        labels.insert(
            label.to_string(),
            source_name(source).expect("checked above").into(),
        );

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

        if prompt.shots.is_empty() {
            deps.remove_all(&kept)?;
        }

        let shown = if files.is_empty() {
            "no model".into()
        } else {
            files.join(", ")
        };
        listing.push_str(&format!("{label}: {shown}\n"));
    }

    if prompt.shots.is_empty() {
        deps.remove_dir(&out.join("models"))?;
    }

    deps.write_file(
        &record.join("judge-order.json"),
        Value::Object(labels).to_string().as_bytes(),
    )?;

    Ok(deps.write_stdout(listing.as_bytes())?)
}

/// The name the rankings give `source`.
fn source_name(source: &str) -> Option<&'static str> {
    match source {
        "1" => Some("run 1"),

        "2" => Some("run 2"),

        "r1" => Some("reference 1"),

        "r2" => Some("reference 2"),

        _ => None,
    }
}

/// The slot folder `source` names for `directory`.
fn slot(
    root: &Path,
    dirs: &RoundDirs,
    reference: Option<&str>,
    directory: &str,
    source: &str,
) -> PathBuf {
    let run = if source.ends_with('1') {
        directory.to_string()
    } else {
        format!("{directory}-2")
    };

    match (source.starts_with('r'), reference) {
        (true, Some(reference)) => root.join("rounds").join(reference).join("slots").join(run),

        _ => dirs.slot_dir(&run),
    }
}
