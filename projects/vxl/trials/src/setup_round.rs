use crate::{
    ArmOptions, Result, TrialArmRecord, TrialRound, dependencies::Dependencies, harness_dir,
    home_dir, load_prompts, read_json, run_checked, sha256, shell_quote, tree_sha256, trees_match,
    trial_error, trials_root, utc_stamp,
};
use serde_json::{Map, Value};
use std::{
    collections::BTreeMap,
    ffi::OsString,
    path::{self, Path},
};

/// Prepares a round: clears the slots, gives each its arm, and records the
/// round in `_runs/round.json`. Slot 1 of each prompt runs `arms[0]`, and its
/// `-2` slot runs `arms[1]`. The slots' snapshot hook runs a copy of this
/// executable under the subcommands this process ran under.
pub fn setup_round(dependencies: &impl Dependencies, arms: &[ArmOptions; 2]) -> Result<()> {
    let deps = dependencies;
    let root = trials_root(deps)?;
    let here = harness_dir(deps)?;
    let prompts = load_prompts(deps, &here)?;

    if deps.stat(&root.join("_runs"))?.is_some() {
        return Err(trial_error(format!(
            "{} holds a round; move it aside with `tyt vxl dev trials archive` first",
            root.join("_runs").display()
        )));
    }

    let dirty = !deps
        .run_capture(
            Path::new("git"),
            &args(["-C", &here.to_string_lossy(), "diff", "--quiet", "HEAD"]),
        )?
        .success();
    let commit = output_text(run_checked(
        deps,
        Path::new("git"),
        &args(["-C", &here.to_string_lossy(), "rev-parse", "HEAD"]),
    )?);
    let claude = output_text(run_checked(
        deps,
        Path::new("claude"),
        &args(["--version"]),
    )?);
    let trusted = trusted_projects(deps)?;

    // The slots run the snapshot hook from a copy of this executable, so a
    // later install leaves the round alone.
    let harness = root.join("_harness");
    deps.create_dir_all(&harness)?;
    let hook = snapshot_hook(deps, &harness)?;

    let mut records = BTreeMap::new();

    for (index, arm) in arms.iter().enumerate() {
        let n = index + 1;
        records.insert(
            n.to_string(),
            prepare_arm(deps, &harness.join(format!("arm-{n}")), arm)?,
        );
    }

    // Claude Code loads a user-level skill in place of a slot's skill of
    // the same name.
    let user_skill = home_dir(deps)?.join(".claude/skills/vxl-model");

    if deps.stat(&user_skill)?.is_some() {
        for n in 1..=2 {
            if !trees_match(deps, &user_skill, &harness.join(format!("arm-{n}/skill")))? {
                return Err(trial_error(format!(
                    "{} differs from arm {n}'s skill and would replace it; move it aside first",
                    user_skill.display()
                )));
            }
        }
    }

    let settings = String::from_utf8_lossy(&deps.read_file(&here.join("settings.json"))?)
        .replace("@SNAPSHOT@", json_string_body(&hook).as_str());
    let mut untrusted = 0;

    for prompt in &prompts {
        for n in 1..=2 {
            let slot = root.join(prompt.run(n));
            let skills = slot.join(".claude/skills");
            deps.remove_all(&skills)?;
            deps.create_dir_all(&skills.join("vxl-model"))?;

            for name in deps.list_dir(&slot)? {
                if name != ".claude" {
                    deps.remove_all(&slot.join(name))?;
                }
            }

            deps.copy_tree(
                &harness.join(format!("arm-{n}/skill")),
                &skills.join("vxl-model"),
            )?;
            deps.write_file(&slot.join(".claude/settings.json"), settings.as_bytes())?;

            let accepted = trusted
                .get(slot.to_string_lossy().as_ref())
                .and_then(|project| project.get("hasTrustDialogAccepted"));

            if accepted != Some(&Value::Bool(true)) {
                untrusted += 1;
            }
        }
    }

    let round = TrialRound {
        date: utc_stamp(deps.now()),
        commit: commit.trim().to_owned(),
        dirty,
        claude_version: claude.split(' ').next().unwrap_or("").trim().to_owned(),
        arms: records,
    };
    let text = format!(
        "{}\n",
        serde_json::to_string_pretty(&round).expect("a round serializes")
    );
    deps.create_dir_all(&root.join("_runs"))?;
    deps.write_file(&root.join("_runs/round.json"), text.as_bytes())?;
    deps.write_stdout(text.as_bytes())?;

    if untrusted > 0 {
        deps.write_stderr(
            format!(
                "{untrusted} slots are untrusted, and a headless session ignores their \
                 settings.\nRun `tyt vxl dev trials trust` yourself to trust them.\n"
            )
            .as_bytes(),
        )?;
    }

    Ok(())
}

/// Copies this executable into `harness` and returns the shell command that
/// runs its `trials snapshot`. The command keeps the subcommands this process
/// ran under, such as `vxl dev trials` under tyt.
fn snapshot_hook(dependencies: &impl Dependencies, harness: &Path) -> Result<String> {
    let exe = dependencies.current_exe()?;
    let name = exe
        .file_name()
        .ok_or_else(|| trial_error(format!("{} names no file", exe.display())))?;
    let copy = harness.join(name);
    dependencies.copy_file(&exe, &copy)?;

    let args = dependencies.args();
    let trials = args
        .iter()
        .skip(1)
        .position(|arg| arg == "trials")
        .ok_or_else(|| trial_error("the process ran no `trials` command"))?;
    let mut words = vec![shell_quote(&copy.to_string_lossy())];
    words.extend(args[1..=trials + 1].iter().map(|arg| shell_quote(arg)));
    words.push("snapshot".into());

    Ok(words.join(" "))
}

/// Fills the arm folder `arm` with its vxl binary and skill and returns the
/// arm's record.
fn prepare_arm(
    dependencies: &impl Dependencies,
    arm: &Path,
    flags: &ArmOptions,
) -> Result<TrialArmRecord> {
    let deps = dependencies;
    let binary = match &flags.vxl {
        Some(binary) => binary.clone(),

        None => deps
            .find_program("vxl")
            .ok_or_else(|| trial_error("no vxl installed"))?,
    };

    if !deps
        .stat(&binary)?
        .is_some_and(|stat| stat.is_file && stat.is_executable)
    {
        return Err(trial_error(format!(
            "{} is no vxl binary",
            binary.display()
        )));
    }

    deps.remove_all(arm)?;
    deps.create_dir_all(&arm.join("bin"))?;
    deps.create_dir_all(&arm.join("skill"))?;

    let binary = path::absolute(&binary)?;
    let skill = flags.skill.as_deref().map(path::absolute).transpose()?;
    let vxl = arm.join("bin/vxl");
    deps.copy_file(&binary, &vxl)?;

    match &skill {
        Some(skill) if deps.stat(skill)?.is_some_and(|stat| stat.is_dir) => {
            if !deps
                .stat(&skill.join("SKILL.md"))?
                .is_some_and(|stat| stat.is_file)
            {
                return Err(trial_error(format!(
                    "{} holds no SKILL.md",
                    skill.display()
                )));
            }

            deps.copy_tree(skill, &arm.join("skill"))?;
        }

        Some(skill) => deps.copy_file(skill, &arm.join("skill/SKILL.md"))?,

        None => {
            let printed = run_checked(
                deps,
                &vxl,
                &args(["integration", "skill", "vxl-model", "print"]),
            )?;
            deps.write_file(&arm.join("skill/SKILL.md"), &printed)?;
        }
    }

    let version = output_text(run_checked(deps, &vxl, &args(["--version"]))?);
    let version = version
        .split(' ')
        .nth(1)
        .ok_or_else(|| trial_error(format!("{} printed no version", binary.display())))?;
    let skill_md =
        String::from_utf8_lossy(&deps.read_file(&arm.join("skill/SKILL.md"))?).into_owned();
    let skill_version: String = skill_md
        .lines()
        .filter_map(|line| line.strip_prefix("  vxl-version: \"")?.strip_suffix('"'))
        .map(|version| format!("{version}\n"))
        .collect();

    Ok(TrialArmRecord {
        vxl: binary.to_string_lossy().into_owned(),
        vxl_version: version.trim().to_owned(),
        vxl_sha256: sha256(&deps.read_file(&vxl)?),
        skill: skill.map_or("printed".into(), |skill| {
            skill.to_string_lossy().into_owned()
        }),
        skill_vxl_version: skill_version.trim_end_matches('\n').to_owned(),
        skill_sha256: tree_sha256(deps, &arm.join("skill"))?,
        model: flags.model.clone(),
        effort: flags.effort.clone(),
    })
}

/// The projects `~/.claude.json` lists, or none when it is missing.
fn trusted_projects(dependencies: &impl Dependencies) -> Result<Map<String, Value>> {
    let path = home_dir(dependencies)?.join(".claude.json");

    if dependencies.stat(&path)?.is_none() {
        return Ok(Map::new());
    }

    Ok(read_json::<Value>(dependencies, &path)?
        .get("projects")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default())
}

/// `text` escaped for the inside of a JSON string.
fn json_string_body(text: &str) -> String {
    let quoted = serde_json::to_string(text).expect("a string serializes");

    quoted[1..quoted.len() - 1].into()
}

/// A program's output as text.
fn output_text(bytes: Vec<u8>) -> String {
    String::from_utf8_lossy(&bytes).into_owned()
}

/// `words` as program arguments.
fn args<const N: usize>(words: [&str; N]) -> Vec<OsString> {
    words.into_iter().map(OsString::from).collect()
}
