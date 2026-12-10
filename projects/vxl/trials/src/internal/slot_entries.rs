use crate::{Result, dependencies::Dependencies};
use std::{path::Path, time::SystemTime};

/// The paths under `slot`, relative to it, whose names pass `matches` and
/// that changed after `after` when given. The slot's own `.claude` folder is
/// skipped. The order follows the folders.
pub fn slot_entries(
    dependencies: &impl Dependencies,
    slot: &Path,
    matches: &dyn Fn(&str) -> bool,
    after: Option<SystemTime>,
) -> Result<Vec<String>> {
    let mut found = Vec::new();
    walk(dependencies, slot, "", true, matches, after, &mut found)?;

    Ok(found)
}

fn walk(
    dependencies: &impl Dependencies,
    dir: &Path,
    prefix: &str,
    top: bool,
    matches: &dyn Fn(&str) -> bool,
    after: Option<SystemTime>,
    found: &mut Vec<String>,
) -> Result<()> {
    let mut names = dependencies.list_dir(dir)?;
    names.sort();

    for name in names {
        if top && name == ".claude" {
            continue;
        }

        let path = dir.join(&name);
        let relative = format!("{prefix}{name}");
        let Some(stat) = dependencies.stat(&path)? else {
            continue;
        };

        if matches(&name) && after.is_none_or(|after| stat.modified > after) {
            found.push(relative.clone());
        }

        if stat.is_dir {
            walk(
                dependencies,
                &path,
                &format!("{relative}/"),
                false,
                matches,
                after,
                found,
            )?;
        }
    }

    Ok(())
}
