use crate::{
    BumpKind, Dependencies, Error, Result, cargo_metadata, columns, plan_release,
    set_package_version, set_requirement,
};
use clap::Parser;
use std::collections::HashSet;

/// Applies the plan to the manifests and refreshes the lockfile.
///
/// It sets each bumped crate's version and raises every requirement on a crate
/// taking a breaking bump. It errors when the lockfile then resolves a
/// workspace crate from crates.io.
#[derive(Clone, Debug, Parser)]
#[command(name = "bump")]
pub struct ReleaseBump {
    /// The crates to bump as patches, comma-separated.
    #[arg(value_name = "crates", long, value_delimiter = ',')]
    pub patch: Vec<String>,

    /// The crates to release.
    #[arg(value_name = "crate", required = true)]
    pub crates: Vec<String>,
}

impl ReleaseBump {
    /// Bumps the versions.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        let release = plan_release(&dependencies, &self.crates, &self.patch)?;
        let rows: Vec<_> = release.bumps.iter().map(|bump| bump.row()).collect();
        dependencies.write_stdout(columns(&rows).as_bytes())?;

        for bump in &release.bumps {
            if bump.kind == BumpKind::New {
                continue;
            }

            let package = release
                .packages
                .iter()
                .find(|package| package.name == bump.name)
                .expect("a planned crate is a workspace crate");
            let manifest = dependencies.read_to_string(&package.manifest_path)?;
            let updated = set_package_version(&manifest, &bump.new)?;
            dependencies.write(&package.manifest_path, &updated)?;

            if bump.kind == BumpKind::Breaking {
                for other in &release.packages {
                    let manifest = dependencies.read_to_string(&other.manifest_path)?;
                    let updated = set_requirement(&manifest, &bump.name, &bump.new)?;

                    if updated != manifest {
                        dependencies.write(&other.manifest_path, &updated)?;
                    }
                }
            }
        }

        dependencies.run(&release.root, "cargo", &["update", "-w"])?;

        let resolved = cargo_metadata(&dependencies, &release.root, false)?;
        let workspace: HashSet<&str> = resolved
            .iter()
            .filter(|package| package.source.is_none())
            .map(|package| package.name.as_str())
            .collect();
        let stale: Vec<String> = resolved
            .iter()
            .filter(|package| package.source.is_some() && workspace.contains(package.name.as_str()))
            .map(|package| format!("{} {}", package.name, package.version))
            .collect();

        if !stale.is_empty() {
            return Err(Error::Release(format!(
                "the lockfile resolves workspace crates from crates.io:\n{}",
                stale.join("\n")
            )));
        }

        Ok(())
    }
}
