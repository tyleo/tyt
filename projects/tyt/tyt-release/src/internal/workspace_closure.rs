use crate::{Error, Package, Result};
use std::collections::BTreeSet;

/// The crates `named` and every workspace crate they need, skipping
/// dev-dependencies, in `packages` order. Errors on a name that is no
/// workspace crate.
pub fn workspace_closure<'a>(
    packages: &'a [Package],
    named: &[String],
) -> Result<Vec<&'a Package>> {
    let find = |name: &str| packages.iter().find(|package| package.name == name);

    let unknown: Vec<&str> = named
        .iter()
        .map(String::as_str)
        .filter(|name| find(name).is_none())
        .collect();

    if !unknown.is_empty() {
        return Err(Error::Release(format!(
            "not workspace crates: {}",
            unknown.join(", ")
        )));
    }

    let mut closure: BTreeSet<&str> = named.iter().map(String::as_str).collect();
    let mut pending: Vec<&str> = closure.iter().copied().collect();

    while let Some(name) = pending.pop() {
        let package = find(name).expect("the closure holds workspace crates");

        for dependency in &package.dependencies {
            if dependency.is_dev() || find(&dependency.name).is_none() {
                continue;
            }

            if closure.insert(dependency.name.as_str()) {
                pending.push(dependency.name.as_str());
            }
        }
    }

    Ok(packages
        .iter()
        .filter(|package| closure.contains(package.name.as_str()))
        .collect())
}
