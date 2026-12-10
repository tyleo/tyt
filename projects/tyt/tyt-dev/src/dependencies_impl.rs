use crate::{Dependencies, Error, Result};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};
use tyt_release::DependenciesImpl as TytReleaseDependenciesImpl;
#[cfg(feature = "quest")]
use voxrender_bench_adb::DependenciesImpl as VoxrenderBenchAdbDependenciesImpl;
#[cfg(feature = "vxl")]
use vxl::TrialsDependenciesImpl as VxlTrialsDependenciesImpl;

/// Dependencies backed by the real filesystem, processes, and stdout.
#[derive(Clone, Copy, Debug, Default)]
pub struct DependenciesImpl;

impl Dependencies for DependenciesImpl {
    type TytReleaseDependencies = TytReleaseDependenciesImpl;

    fn tyt_release_dependencies(&self) -> Self::TytReleaseDependencies {
        TytReleaseDependenciesImpl
    }

    #[cfg(feature = "quest")]
    type VoxrenderBenchAdbDependencies = VoxrenderBenchAdbDependenciesImpl;

    #[cfg(feature = "quest")]
    fn voxrender_bench_adb_dependencies(&self) -> Self::VoxrenderBenchAdbDependencies {
        VoxrenderBenchAdbDependenciesImpl
    }

    #[cfg(feature = "vxl")]
    type VxlTrialsDependencies = VxlTrialsDependenciesImpl;

    #[cfg(feature = "vxl")]
    fn vxl_trials_dependencies(&self) -> Self::VxlTrialsDependencies {
        VxlTrialsDependenciesImpl
    }

    fn create_dir_all<P: AsRef<Path>>(&self, path: P) -> Result<()> {
        Ok(fs::create_dir_all(path)?)
    }

    fn read_dir<P: AsRef<Path>>(&self, path: P) -> Result<Vec<PathBuf>> {
        let mut entries = Vec::new();
        for entry in fs::read_dir(path)? {
            entries.push(entry?.path());
        }
        Ok(entries)
    }

    fn read_to_string<P: AsRef<Path>>(&self, path: P) -> Result<String> {
        Ok(fs::read_to_string(path)?)
    }

    fn write<P: AsRef<Path>>(&self, path: P, contents: &str) -> Result<()> {
        Ok(fs::write(path, contents)?)
    }

    fn write_stdout(&self, contents: &[u8]) -> Result<()> {
        Ok(tyt_injection::write_stdout(contents)?)
    }

    fn workspace_root(&self) -> Result<PathBuf> {
        let mut dir = env::current_dir()?;
        loop {
            let cargo_toml = dir.join("Cargo.toml");
            if cargo_toml.is_file() {
                let contents = fs::read_to_string(&cargo_toml)?;
                if contents.contains("[workspace]") {
                    return Ok(dir);
                }
            }
            if !dir.pop() {
                return Err(Error::Dev(
                    "could not find workspace root (no Cargo.toml with [workspace])".into(),
                ));
            }
        }
    }

    fn on_path(&self, program: &str) -> bool {
        env::var_os("PATH")
            .is_some_and(|path| env::split_paths(&path).any(|dir| dir.join(program).is_file()))
    }

    fn run(&self, dir: &Path, program: &str, args: &[&str]) -> Result<bool> {
        Ok(Command::new(program)
            .args(args)
            .current_dir(dir)
            .status()?
            .success())
    }

    fn output(&self, dir: &Path, program: &str, args: &[&str]) -> Result<Vec<u8>> {
        let output = Command::new(program).args(args).current_dir(dir).output()?;

        if !output.status.success() {
            return Err(Error::Dev(format!(
                "`{program} {}` failed: {}",
                args.join(" "),
                String::from_utf8_lossy(&output.stderr).trim()
            )));
        }

        Ok(output.stdout)
    }
}
