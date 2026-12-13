use crate::{
    ResolvePrefsPaths, Result,
    commands::{SdfDocBuildProfile, SdfDocConfig},
    load_profile_set,
};
use std::collections::BTreeMap;
use ty_preferences::{Dependencies as PreferencesDependencies, ProfileSet};

/// The profiles `sdf-doc build` can apply from the `.vxlconfig` layers'
/// `sdfDoc.build.profiles`. The user's layer loads first and the working
/// directory's last.
pub fn load_sdf_doc_build_profile_set(
    dependencies: &(impl PreferencesDependencies + ResolvePrefsPaths),
) -> Result<ProfileSet<SdfDocBuildProfile>> {
    load_profile_set(
        dependencies,
        "sdfDoc",
        BTreeMap::new(),
        |config: SdfDocConfig| config.build.profiles,
    )
}
