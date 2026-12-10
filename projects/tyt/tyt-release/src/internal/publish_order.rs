use crate::{Error, Package, Result};
use std::collections::BTreeSet;

/// The crates of `set` in publish order: each after every crate of `set` it
/// depends on, dev-dependencies included, and by name among crates ready at
/// once. Errors on a dependency cycle.
pub fn publish_order(packages: &[Package], set: &[String]) -> Result<Vec<String>> {
    let mut left: BTreeSet<&str> = set.iter().map(String::as_str).collect();
    let mut done: Vec<String> = Vec::new();

    let needs = |name: &str| -> Vec<&str> {
        packages
            .iter()
            .find(|package| package.name == name)
            .expect("a crate to publish is a workspace crate")
            .dependencies
            .iter()
            .map(|dependency| dependency.name.as_str())
            .filter(|dependency| set.iter().any(|name| name == dependency))
            .collect()
    };

    while !left.is_empty() {
        let ready: Vec<&str> = left
            .iter()
            .copied()
            .filter(|name| {
                needs(name)
                    .iter()
                    .all(|dependency| done.iter().any(|done| done == dependency))
            })
            .collect();

        if ready.is_empty() {
            let left: Vec<&str> = left.into_iter().collect();

            return Err(Error::Release(format!(
                "dependency cycle among {}",
                left.join(", ")
            )));
        }

        for name in ready {
            left.remove(name);
            done.push(name.to_string());
        }
    }

    Ok(done)
}

#[cfg(test)]
mod tests {
    use crate::{Package, PackageDependency, publish_order};

    fn package(name: &str, dependencies: &[&str]) -> Package {
        Package {
            name: name.to_string(),
            version: "0.1.0".to_string(),
            manifest_path: format!("/repo/{name}/Cargo.toml").into(),
            source: None,
            dependencies: dependencies
                .iter()
                .map(|name| PackageDependency {
                    name: name.to_string(),
                    kind: Some("dev".to_string()),
                })
                .collect(),
        }
    }

    #[test]
    fn publishes_dependencies_first() {
        let packages = vec![
            package("b", &["c"]),
            package("a", &[]),
            package("c", &["a"]),
        ];
        let set = ["a", "b", "c"].map(str::to_string);

        assert_eq!(publish_order(&packages, &set).unwrap(), ["a", "c", "b"]);
    }

    #[test]
    fn a_cycle_errors() {
        let packages = vec![package("a", &["b"]), package("b", &["a"])];
        let set = ["a", "b"].map(str::to_string);

        assert!(publish_order(&packages, &set).is_err());
    }
}
