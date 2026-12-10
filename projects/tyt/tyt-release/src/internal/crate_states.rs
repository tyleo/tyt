use crate::{CrateState, Dependencies, Error, Package, Result};
use std::{collections::BTreeMap, path::Path};

/// The state of each crate of `closure` in the repository at `root`, by name.
pub fn crate_states(
    dependencies: &impl Dependencies,
    root: &Path,
    closure: &[&Package],
) -> Result<BTreeMap<String, CrateState>> {
    let mut states = BTreeMap::new();

    for package in closure {
        let tag = format!("{}@{}", package.name, package.version);
        let tag_ref = format!("refs/tags/{tag}");

        let state =
            if !dependencies.succeeds(root, "git", &["rev-parse", "-q", "--verify", &tag_ref])? {
                CrateState::New
            } else {
                let relative = package.dir().strip_prefix(root).map_err(|_| {
                    Error::Release(format!(
                        "{} sits outside the repository at {}",
                        package.name,
                        root.display()
                    ))
                })?;
                let relative = relative.to_str().ok_or_else(|| {
                    Error::Release(format!("{} has a path that is not UTF-8", package.name))
                })?;

                let relative_flag = format!("--relative={relative}");
                let diff = dependencies.output(
                    root,
                    "git",
                    &[
                        "diff",
                        "--name-only",
                        &relative_flag,
                        &tag,
                        "HEAD",
                        "--",
                        relative,
                    ],
                )?;
                let diff = String::from_utf8_lossy(&diff);

                if diff.trim().is_empty() {
                    CrateState::Same
                } else {
                    let listed = dependencies.output(
                        root,
                        "cargo",
                        &["package", "--list", "--allow-dirty", "-p", &package.name],
                    )?;
                    let listed = String::from_utf8_lossy(&listed);
                    let packaged: Vec<&str> = listed.lines().collect();

                    if diff.lines().any(|changed| packaged.contains(&changed)) {
                        CrateState::Changed
                    } else {
                        CrateState::Same
                    }
                }
            };

        states.insert(package.name.clone(), state);
    }

    Ok(states)
}
