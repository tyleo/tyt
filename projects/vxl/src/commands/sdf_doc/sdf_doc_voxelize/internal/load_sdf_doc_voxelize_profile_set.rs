use crate::{
    ResolvePrefsPaths, Result,
    commands::{SdfDocConfig, SdfDocVoxelizeProfile},
    load_profile_set,
};
use std::collections::BTreeMap;
use ty_preferences::{Dependencies as PreferencesDependencies, ProfileSet};

/// The profiles `sdf-doc voxelize` can apply from the `.vxlconfig` layers'
/// `sdfDoc.voxelize.profiles`. The user's layer loads first and the working
/// directory's last.
pub fn load_sdf_doc_voxelize_profile_set(
    dependencies: &(impl PreferencesDependencies + ResolvePrefsPaths),
) -> Result<ProfileSet<SdfDocVoxelizeProfile>> {
    load_profile_set(
        dependencies,
        "sdfDoc",
        BTreeMap::new(),
        |config: SdfDocConfig| config.voxelize.profiles,
    )
}
