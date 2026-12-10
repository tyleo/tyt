use crate::{
    REVIEW_VIEWS, Result, RoundDirs, TrialPrompt, analysis_items, crop_tile,
    dependencies::Dependencies, find_sheet, harness_dir, json_field, load_prompts, median,
    other_renders, plain_text, read_json, significant_digits, trial_error, trials_root,
};
use base64::{Engine, engine::general_purpose::STANDARD};
use regex::Regex;
use serde_json::{Value, json};
use std::{
    collections::{BTreeSet, HashMap},
    ffi::OsString,
    path::Path,
};

/// Builds a round's gallery page from its renders, run records, and analyses,
/// with the ranked findings in `findings` when given. Errors when an analysis
/// item sits in no finding. Prints the round's totals.
pub fn build_gallery(
    dependencies: &impl Dependencies,
    round: Option<&str>,
    findings: Option<&Path>,
) -> Result<()> {
    let deps = dependencies;
    let dirs = RoundDirs {
        root: trials_root(deps)?,
        round: round.map(String::from),
    };
    let here = harness_dir(deps)?;
    let runs_dir = dirs.runs_dir();
    let gallery = dirs.base().join("gallery");
    let prompts = load_prompts(deps, &here)?;
    let round_info = read_json(deps, &runs_dir.join("round.json"))?;
    let synthesis = read_json(deps, &runs_dir.join("synthesis.json"))?;

    deps.remove_all(&gallery.join("runs"))?;
    deps.create_dir_all(&gallery)?;

    let mut trials = Vec::new();
    let mut all_runs = Vec::new();

    for prompt in &prompts {
        let path = runs_dir.join(&prompt.dir).join("analysis.json");
        let analysis = read_json(deps, &path)?;
        let context = path.display().to_string();
        let field = |key: &str| json_field(&analysis, key, &context).cloned();
        let mut runs = Vec::new();

        let analysis_runs = field("runs")?;
        let analysis_runs = analysis_runs
            .as_array()
            .ok_or_else(|| trial_error(format!("{context} holds no list of runs")))?;

        for r in analysis_runs {
            let r_field = |key: &str| json_field(r, key, &context).cloned();
            let number = r_field("run")?;
            let run = if number == 1 {
                prompt.dir.clone()
            } else {
                format!("{}-2", prompt.dir)
            };
            let record_path = runs_dir.join(&run).join("result.json");
            let record = read_json(deps, &record_path)?;
            let record_context = record_path.display().to_string();
            let number_of = |key: &str| -> Result<f64> {
                json_field(&record, key, &record_context)?
                    .as_f64()
                    .ok_or_else(|| trial_error(format!("{record_context} holds no number {key}")))
            };
            let (views, extras, passes) = copy_images(
                deps,
                &gallery,
                &dirs.slot_dir(&run),
                &runs_dir.join(&run),
                &run,
            )?;
            let voxel_size = r_field("voxelSize")?;

            let entry = json!({
                "run": number,
                "dir": run,
                "verdict": r_field("verdict")?,
                "skillLoaded": r_field("skillLoaded")?,
                "passes": r_field("passes")?,
                "failedPasses": r_field("failedPasses")?,
                "minutes": round_to(number_of("duration_ms")? / 60000.0, 1),
                "cost": round_to(number_of("total_cost_usd")?, 2),
                "turns": json_field(&record, "num_turns", &record_context)?,
                "voxels": r_field("voxels")?,
                "voxelSize": size_label(meters(&voxel_size)),
                "pieces": r_field("pieces")?,
                "caption": r_field("caption")?,
                "assessment": r_field("assessment")?,
                "progress": r_field("progress")?,
                "failures": r_field("failures")?,
                "flatColors": r_field("flatColors")?,
                "operationsLacked": r_field("operationsLacked")?,
                "reportDataLacked": r_field("reportDataLacked")?,
                "views": views,
                "extras": extras,
                "passImages": passes,
            });
            all_runs.push(entry.clone());
            runs.push(entry);
        }

        trials.push(json!({
            "num": prompt.num,
            "dir": prompt.dir,
            "prompt": prompt.prompt,
            "stress": prompt.stress.clone().unwrap_or_default(),
            "comparison": field("comparison")?,
            "stressFindings": field("stressFindings")?,
            "better": field("better")?,
            "runs": runs,
        }));
    }

    let stats = run_stats(&trials, &all_runs);
    let findings = match &findings {
        Some(findings_dir) => Some(place_findings(
            deps,
            findings_dir,
            &runs_dir,
            &prompts,
            &gallery,
        )?),

        None => None,
    };

    let data = json!({
        "round": round_info,
        "stats": stats,
        "trials": trials,
        "findings": findings,
        "synthesis": synthesis,
    });
    let template =
        String::from_utf8_lossy(&deps.read_file(&here.join("gallery-template.html"))?).into_owned();
    let payload = data.to_string().replace("</", "<\\/");
    deps.write_file(
        &gallery.join("index.html"),
        template.replace("/*DATA*/", &payload).as_bytes(),
    )?;

    Ok(deps.write_stdout(format!("{stats}\n").as_bytes())?)
}

/// Crops a run's final review sheet into its views, copies its other PNGs, and
/// shrinks each pass's hero view into a data URI. The pass renders ride in the
/// page because a published page holds at most 511 files.
fn copy_images(
    dependencies: &impl Dependencies,
    gallery: &Path,
    slot: &Path,
    record: &Path,
    run: &str,
) -> Result<(Vec<String>, Vec<String>, Vec<String>)> {
    let deps = dependencies;
    let out = gallery.join("runs").join(run);
    deps.create_dir_all(&out)?;
    let sheet = find_sheet(deps, slot)?;
    let mut views = Vec::new();

    if let Some(sheet) = &sheet {
        for (index, view) in REVIEW_VIEWS.iter().enumerate() {
            let target = out.join(format!("{view}.png"));
            crop_tile(deps, &slot.join(sheet), index, &[target.into()])?;
            views.push(view.to_string());
        }
    }

    let mut extras = Vec::new();

    for name in other_renders(deps, slot, sheet.as_deref())? {
        let stem = name.strip_suffix(".png").expect("a render ends in .png");
        deps.copy_file(&slot.join(&name), &out.join(format!("extra-{stem}.png")))?;
        extras.push(format!("extra-{stem}"));
    }

    let mut passes = Vec::new();
    let passes_dir = record.join("passes");

    if deps.stat(&passes_dir)?.is_some_and(|stat| stat.is_dir) {
        let mut snapshots = deps.list_dir(&passes_dir)?;
        snapshots.sort();

        for snapshot in snapshots {
            let folder = passes_dir.join(&snapshot);

            if let Some(pass_sheet) = find_sheet(deps, &folder)? {
                let convert: Vec<OsString> = ["-resize", "360x360", "-quality", "82", "webp:-"]
                    .into_iter()
                    .map(OsString::from)
                    .collect();
                let webp = crop_tile(deps, &folder.join(pass_sheet), 0, &convert)?;
                passes.push(format!("data:image/webp;base64,{}", STANDARD.encode(webp)));
            }
        }
    }

    Ok((views, extras, passes))
}

/// The round's totals over its runs.
fn run_stats(trials: &[Value], runs: &[Value]) -> Value {
    let count = |test: &dyn Fn(&Value) -> bool| runs.iter().filter(|run| test(run)).count();
    let sum = |key: &str| runs.iter().filter_map(|run| run[key].as_f64()).sum::<f64>();
    let minutes: Vec<f64> = runs
        .iter()
        .filter_map(|run| run["minutes"].as_f64())
        .collect();

    json!({
        "prompts": trials.len(),
        "runs": runs.len(),
        "loaded": count(&|run| run["skillLoaded"] == true),
        "good": count(&|run| run["verdict"] == "good"),
        "fair": count(&|run| run["verdict"] == "fair"),
        "poor": count(&|run| run["verdict"] == "poor" || run["verdict"] == "failed"),
        "medianMinutes": round_to(median(&minutes), 1),
        "cost": round_to(sum("cost"), 2),
        "passes": sum("passes") as i64,
        "failedPasses": sum("failedPasses") as i64,
    })
}

/// Reads the findings in `findings_dir`, replaces each finding's evidence ids
/// with the items they name, and copies the findings' images into the
/// gallery. Errors when an item sits in no finding.
fn place_findings(
    dependencies: &impl Dependencies,
    findings_dir: &Path,
    runs_dir: &Path,
    prompts: &[TrialPrompt],
    gallery: &Path,
) -> Result<Value> {
    let deps = dependencies;
    let path = findings_dir.join("findings.json");
    let mut findings = read_json(deps, &path)?;
    let recorded: HashMap<String, Value> = analysis_items(deps, runs_dir, prompts)?
        .into_iter()
        .map(|(id, item)| (id, item.to_json()))
        .collect();
    let list = findings
        .get_mut("findings")
        .and_then(Value::as_array_mut)
        .ok_or_else(|| trial_error(format!("{} lists no findings", path.display())))?;
    let mut placed = BTreeSet::new();

    for finding in list.iter_mut() {
        let evidence = finding
            .get_mut("evidence")
            .and_then(Value::as_array_mut)
            .ok_or_else(|| {
                trial_error(format!("a finding in {} lists no evidence", path.display()))
            })?;

        for id in evidence.iter_mut() {
            let key = id
                .as_str()
                .ok_or_else(|| trial_error(format!("evidence {id} is no item id")))?
                .to_string();
            let item = recorded
                .get(&key)
                .ok_or_else(|| trial_error(format!("no analysis item {key}")))?;
            placed.insert(key);
            *id = item.clone();
        }
    }

    let unplaced: BTreeSet<&String> = recorded.keys().filter(|id| !placed.contains(*id)).collect();

    if !unplaced.is_empty() {
        return Err(trial_error(format!(
            "no finding holds {}",
            unplaced.into_iter().cloned().collect::<Vec<_>>().join(", ")
        )));
    }

    let target = gallery.join("findings");
    deps.remove_all(&target)?;
    copy_without_json(deps, findings_dir, &target)?;

    Ok(findings)
}

/// Copies the tree `from` to `to`, leaving out its `.json` files.
fn copy_without_json(dependencies: &impl Dependencies, from: &Path, to: &Path) -> Result<()> {
    dependencies.create_dir_all(to)?;

    for name in dependencies.list_dir(from)? {
        let path = from.join(&name);

        if dependencies.stat(&path)?.is_some_and(|stat| stat.is_dir) {
            copy_without_json(dependencies, &path, &to.join(&name))?;
        } else if !name.ends_with(".json") {
            dependencies.copy_file(&path, &to.join(&name))?;
        }
    }

    Ok(())
}

/// The first number in `text`, as the voxel size field gives it in meters.
fn meters(value: &Value) -> Option<f64> {
    let text = plain_text(value);
    let number = Regex::new(r"\d+(\.\d+)?").expect("the pattern compiles");

    number.find(&text)?.as_str().parse().ok()
}

/// A voxel size as the gallery labels it.
fn size_label(value: Option<f64>) -> String {
    match value {
        None => String::new(),

        Some(value) if value >= 0.1 => format!("{} m", significant_digits(value)),

        Some(value) if value >= 0.01 => format!("{} cm", significant_digits(value * 100.0)),

        Some(value) => format!("{} mm", significant_digits(value * 1000.0)),
    }
}

/// `value` rounded to `digits` decimals.
fn round_to(value: f64, digits: i32) -> f64 {
    let scale = 10f64.powi(digits);

    (value * scale).round() / scale
}
