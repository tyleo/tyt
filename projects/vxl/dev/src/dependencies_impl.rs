use crate::Dependencies;
use voxrender_bench_adb::DependenciesImpl as VoxrenderBenchAdbDependenciesImpl;
use vxl_trials::dependencies::DependenciesImpl as VxlTrialsDependenciesImpl;

/// Dependencies backed by the Quest bench's and the trials' real ones.
#[derive(Clone, Copy, Debug, Default)]
pub struct DependenciesImpl;

impl Dependencies for DependenciesImpl {
    type VoxrenderBenchAdbDependencies = VoxrenderBenchAdbDependenciesImpl;

    fn voxrender_bench_adb_dependencies(&self) -> Self::VoxrenderBenchAdbDependencies {
        VoxrenderBenchAdbDependenciesImpl
    }

    type VxlTrialsDependencies = VxlTrialsDependenciesImpl;

    fn vxl_trials_dependencies(&self) -> Self::VxlTrialsDependencies {
        VxlTrialsDependenciesImpl
    }
}
