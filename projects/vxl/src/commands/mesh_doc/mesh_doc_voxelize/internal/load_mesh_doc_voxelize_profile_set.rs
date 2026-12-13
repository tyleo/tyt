use crate::{
    ResolvePrefsPaths, Result,
    commands::{MeshDocConfig, MeshDocVoxelizeProfile},
    load_profile_set,
};
use std::collections::BTreeMap;
use ty_preferences::{Dependencies as PreferencesDependencies, ProfileSet};

/// The profiles `mesh-doc voxelize` can apply: the `.vxlconfig` layers'
/// `meshDoc.voxelize.profiles`, the user's first and the working directory's
/// last.
pub fn load_mesh_doc_voxelize_profile_set(
    dependencies: &(impl PreferencesDependencies + ResolvePrefsPaths),
) -> Result<ProfileSet<MeshDocVoxelizeProfile>> {
    load_profile_set(
        dependencies,
        "meshDoc",
        BTreeMap::new(),
        |config: MeshDocConfig| config.voxelize.profiles,
    )
}
