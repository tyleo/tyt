use crate::{
    Dependencies, Error, Result, cargo_metadata, index_path, publish_order, repository_root,
    workspace_closure,
};
use clap::Parser;
use serde_json::Value;
use std::time::Duration;

/// How long to wait after crates.io answers `429 Too Many Requests`.
const RATE_LIMIT_WAIT: Duration = Duration::from_secs(90);

/// Uploads the named crates and their workspace dependencies whose versions
/// crates.io lacks.
///
/// It runs one `cargo publish` each, dependencies first. It waits out rate
/// limits and skips published versions, so it can rerun after a failure.
#[derive(Clone, Debug, Parser)]
#[command(name = "publish")]
pub struct ReleasePublish {
    /// Prints the order without uploading.
    #[arg(value_name = "dry-run", long)]
    pub dry_run: bool,

    /// The crates to release.
    #[arg(value_name = "crate", required = true)]
    pub crates: Vec<String>,
}

impl ReleasePublish {
    /// Publishes the crates crates.io lacks.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        let root = repository_root(&dependencies)?;
        let packages = cargo_metadata(&dependencies, &root, true)?;
        let mut unpublished = Vec::new();

        for package in workspace_closure(&packages, &self.crates)? {
            let url = format!("https://index.crates.io/{}", index_path(&package.name));
            let (status, body) = dependencies.http_get(&url)?;

            match status {
                200 => {
                    if !index_lists(&body, &package.version)? {
                        unpublished.push(package.name.clone());
                    }
                }

                404 => unpublished.push(package.name.clone()),

                status => {
                    return Err(Error::Release(format!(
                        "the crates.io index answered {status} for {}",
                        package.name
                    )));
                }
            }
        }

        if unpublished.is_empty() {
            return dependencies.write_stdout(b"every crate is published\n");
        }

        // Dependencies first, dev-dependencies included, since packaging
        // resolves them against crates.io.
        let order = publish_order(&packages, &unpublished)?;

        if self.dry_run {
            return dependencies.write_stdout(format!("{}\n", order.join("\n")).as_bytes());
        }

        for name in order {
            loop {
                let (published, stderr) =
                    dependencies.run_keeping_stderr(&root, "cargo", &["publish", "-p", &name])?;

                if published {
                    break;
                }

                // crates.io answers 429 past a burst of uploads.
                if !stderr.contains("429") {
                    return Err(Error::Release(format!("publishing {name} failed")));
                }

                dependencies.sleep(RATE_LIMIT_WAIT);
            }
        }

        Ok(())
    }
}

/// Whether the crates.io index file `body` lists `version`.
fn index_lists(body: &[u8], version: &str) -> Result<bool> {
    for line in String::from_utf8_lossy(body).lines() {
        if line.trim().is_empty() {
            continue;
        }

        let entry: Value = serde_json::from_str(line)?;

        if entry["vers"].as_str() == Some(version) {
            return Ok(true);
        }
    }

    Ok(false)
}
