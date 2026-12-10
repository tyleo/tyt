use crate::Result;
use std::path::{Path, PathBuf};
use tyt_release::Dependencies as TytReleaseDependencies;
#[cfg(feature = "quest")]
use voxrender_bench_adb::Dependencies as VoxrenderBenchAdbDependencies;
#[cfg(feature = "vxl")]
use vxl::TrialsDependencies as VxlTrialsDependencies;

/// Dependencies for development commands.
pub trait Dependencies {
    type TytReleaseDependencies: TytReleaseDependencies;

    /// The dependencies of the release commands.
    fn tyt_release_dependencies(&self) -> Self::TytReleaseDependencies;

    #[cfg(feature = "quest")]
    type VoxrenderBenchAdbDependencies: VoxrenderBenchAdbDependencies;

    /// The dependencies of the Quest bench commands.
    #[cfg(feature = "quest")]
    fn voxrender_bench_adb_dependencies(&self) -> Self::VoxrenderBenchAdbDependencies;

    #[cfg(feature = "vxl")]
    type VxlTrialsDependencies: VxlTrialsDependencies;

    /// The dependencies of the vxl trials commands.
    #[cfg(feature = "vxl")]
    fn vxl_trials_dependencies(&self) -> Self::VxlTrialsDependencies;

    /// Creates `path` and any missing parent directories.
    fn create_dir_all<P: AsRef<Path>>(&self, path: P) -> Result<()>;

    /// Immediate child paths of `path`.
    fn read_dir<P: AsRef<Path>>(&self, path: P) -> Result<Vec<PathBuf>>;

    /// Reads the file at `path` as UTF-8 text.
    fn read_to_string<P: AsRef<Path>>(&self, path: P) -> Result<String>;

    /// Writes `contents` to `path`, replacing any existing file.
    fn write<P: AsRef<Path>>(&self, path: P, contents: &str) -> Result<()>;

    /// Writes `contents` to stdout.
    fn write_stdout(&self, contents: &[u8]) -> Result<()>;

    /// The nearest ancestor of the current directory whose `Cargo.toml`
    /// declares a `[workspace]`.
    fn workspace_root(&self) -> Result<PathBuf>;

    /// Whether `program` sits on the `PATH`.
    fn on_path(&self, program: &str) -> bool;

    /// Runs `program` with `args` in `dir` on the terminal, and returns whether
    /// it succeeded.
    fn run(&self, dir: &Path, program: &str, args: &[&str]) -> Result<bool>;

    /// Runs `program` with `args` in `dir` and returns its stdout. Errors when
    /// it fails.
    fn output(&self, dir: &Path, program: &str, args: &[&str]) -> Result<Vec<u8>>;
}
