use voxrender_bench_adb::Dependencies as VoxrenderBenchAdbDependencies;
use vxl_trials::dependencies::Dependencies as VxlTrialsDependencies;

/// Supplies the Quest bench's and the trials' dependencies to the commands.
pub trait Dependencies {
    type VoxrenderBenchAdbDependencies: VoxrenderBenchAdbDependencies;

    /// The dependencies of the Quest bench commands.
    fn voxrender_bench_adb_dependencies(&self) -> Self::VoxrenderBenchAdbDependencies;

    type VxlTrialsDependencies: VxlTrialsDependencies;

    /// The dependencies of the trials commands.
    fn vxl_trials_dependencies(&self) -> Self::VxlTrialsDependencies;
}
