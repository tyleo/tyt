use crate::{BumpKind, CrateState, Error, Package, PlannedBump, Result, bumped_version};
use std::collections::{BTreeMap, BTreeSet};

/// The plan's lines for the crates in `states`: each new crate at its current
/// version, then the bumped crates by name.
///
/// A crate bumps when it changed, when `named` lists it, or when it depends on
/// a crate taking a breaking bump. A crate bumps as a patch when `patch` lists
/// it. Errors when `patch` lists a crate outside the plan.
pub fn plan_bumps(
    packages: &[Package],
    states: &BTreeMap<String, CrateState>,
    named: &[String],
    patch: &[String],
) -> Result<Vec<PlannedBump>> {
    let stray: Vec<&str> = patch
        .iter()
        .map(String::as_str)
        .filter(|name| !states.contains_key(*name))
        .collect();

    if !stray.is_empty() {
        return Err(Error::Release(format!(
            "--patch crates outside the plan: {}",
            stray.join(", ")
        )));
    }

    let package = |name: &str| {
        packages
            .iter()
            .find(|package| package.name == name)
            .expect("a planned crate is a workspace crate")
    };
    let kind = |name: &str| {
        if patch.iter().any(|patched| patched == name) {
            BumpKind::Patch
        } else {
            BumpKind::Breaking
        }
    };

    // The bumped crates `name` depends on that take a breaking bump.
    let needs = |name: &str, bumped: &BTreeSet<&str>| -> BTreeSet<String> {
        package(name)
            .dependencies
            .iter()
            .filter(|dependency| {
                !dependency.is_dev()
                    && bumped.contains(dependency.name.as_str())
                    && kind(&dependency.name) == BumpKind::Breaking
            })
            .map(|dependency| dependency.name.clone())
            .collect()
    };

    let mut bumped: BTreeSet<&str> = states
        .iter()
        .filter(|(name, state)| {
            **state == CrateState::Changed || (named.contains(name) && **state != CrateState::New)
        })
        .map(|(name, _)| name.as_str())
        .collect();

    loop {
        let more: Vec<&str> = states
            .iter()
            .filter(|(name, state)| {
                **state != CrateState::New
                    && !bumped.contains(name.as_str())
                    && !needs(name, &bumped).is_empty()
            })
            .map(|(name, _)| name.as_str())
            .collect();

        if more.is_empty() {
            break;
        }

        bumped.extend(more);
    }

    let mut bumps = Vec::new();

    for (name, state) in states {
        if *state == CrateState::New {
            let version = package(name).version.clone();

            bumps.push(PlannedBump {
                name: name.clone(),
                old: version.clone(),
                new: version,
                kind: BumpKind::New,
                reason: String::new(),
            });
        }
    }

    for name in &bumped {
        let version = &package(name).version;
        let reason = if states[*name] == CrateState::Changed {
            "changed".to_string()
        } else if named.iter().any(|named| named == name) {
            "named".to_string()
        } else {
            let needed: Vec<String> = needs(name, &bumped).into_iter().collect();
            format!("needs {}", needed.join(","))
        };

        bumps.push(PlannedBump {
            name: name.to_string(),
            old: version.clone(),
            new: bumped_version(version, kind(name))?,
            kind: kind(name),
            reason,
        });
    }

    Ok(bumps)
}

#[cfg(test)]
mod tests {
    use crate::{BumpKind, CrateState, Package, PackageDependency, PlannedBump, plan_bumps};
    use std::collections::BTreeMap;

    fn package(name: &str, version: &str, dependencies: &[(&str, Option<&str>)]) -> Package {
        Package {
            name: name.to_string(),
            version: version.to_string(),
            manifest_path: format!("/repo/{name}/Cargo.toml").into(),
            source: None,
            dependencies: dependencies
                .iter()
                .map(|(name, kind)| PackageDependency {
                    name: name.to_string(),
                    kind: kind.map(str::to_string),
                })
                .collect(),
        }
    }

    fn workspace() -> Vec<Package> {
        vec![
            package("core", "0.2.3", &[]),
            package("mid", "0.4.0", &[("core", None)]),
            package("app", "1.0.0", &[("mid", None), ("testkit", Some("dev"))]),
            package("testkit", "0.1.0", &[("core", None)]),
            package("fresh", "0.1.0", &[]),
        ]
    }

    fn states(entries: &[(&str, CrateState)]) -> BTreeMap<String, CrateState> {
        entries
            .iter()
            .map(|(name, state)| (name.to_string(), *state))
            .collect()
    }

    fn rows(bumps: &[PlannedBump]) -> Vec<String> {
        bumps.iter().map(|bump| bump.row().join(" ")).collect()
    }

    #[test]
    fn a_breaking_change_bumps_its_dependents() {
        let states = states(&[
            ("app", CrateState::Same),
            ("core", CrateState::Changed),
            ("fresh", CrateState::New),
            ("mid", CrateState::Same),
        ]);

        let bumps = plan_bumps(&workspace(), &states, &["app".to_string()], &[]).unwrap();

        assert_eq!(
            rows(&bumps),
            [
                "fresh 0.1.0 0.1.0 new",
                "app 1.0.0 2.0.0 breaking named",
                "core 0.2.3 0.3.0 breaking changed",
                "mid 0.4.0 0.5.0 breaking needs core",
            ]
        );
    }

    #[test]
    fn a_patch_bump_leaves_its_dependents_alone() {
        let states = states(&[
            ("app", CrateState::Same),
            ("core", CrateState::Changed),
            ("mid", CrateState::Same),
        ]);

        let bumps = plan_bumps(&workspace(), &states, &[], &["core".to_string()]).unwrap();

        assert_eq!(rows(&bumps), ["core 0.2.3 0.2.4 patch changed"]);
        assert_eq!(bumps[0].kind, BumpKind::Patch);
    }

    #[test]
    fn a_patch_outside_the_plan_errors() {
        let states = states(&[("core", CrateState::Same)]);

        assert!(plan_bumps(&workspace(), &states, &[], &["mid".to_string()]).is_err());
    }
}
