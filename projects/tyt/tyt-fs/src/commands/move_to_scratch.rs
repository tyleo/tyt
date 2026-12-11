use crate::{Dependencies, Error, Result, find_files};
use clap::Parser;
use std::{collections::HashSet, path::PathBuf};

/// Moves files to a scratch directory defined in the `.tytconfig` file.
#[derive(Clone, Debug, Parser)]
#[command(name = "move-to-scratch")]
pub struct MoveToScratch {
    /// Gitignore-style patterns selecting the files to move.
    #[arg(value_name = "pattern", required = true)]
    patterns: Vec<String>,
}

impl MoveToScratch {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        let scratch_dir = dependencies.scratch_dir()?;

        let stdout = find_files(&dependencies, &self.patterns)?;
        if stdout.is_empty() {
            return Ok(());
        }

        // Every destination is checked before anything moves, so two matches
        // sharing a file name fail the command instead of one overwriting the
        // other.
        let mut moves = Vec::new();
        let mut dests = HashSet::new();
        for line in stdout.split(|&b| b == b'\n') {
            if line.is_empty() {
                continue;
            }
            let src = PathBuf::from(String::from_utf8_lossy(line).as_ref());
            let file_name = src.file_name().expect("`rg --files` lists only files");
            let dest = scratch_dir.join(file_name);
            if !dests.insert(dest.clone()) {
                return Err(Error::ScratchNameCollision(dest));
            }
            moves.push((line, src, dest));
        }

        dependencies.create_dir_all(&scratch_dir)?;

        for (line, src, dest) in moves {
            dependencies.rename(&src, &dest)?;
            dependencies.write_stdout(line)?;
            dependencies.write_stdout(b"\n")?;
        }

        Ok(())
    }
}
