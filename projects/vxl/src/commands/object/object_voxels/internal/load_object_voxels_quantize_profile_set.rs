use crate::{
    ProfileSet, QuantizeProfile, ResolvePrefsPaths, Result, commands::ObjectConfig,
    load_profile_set,
};
use std::collections::BTreeMap;
use ty_preferences::Dependencies as PreferencesDependencies;

/// The profiles `object voxels quantize` can apply: the `.vxlconfig` layers'
/// `object.voxels.quantize.profiles`, the user's first and the working
/// directory's last.
pub fn load_object_voxels_quantize_profile_set(
    dependencies: &(impl PreferencesDependencies + ResolvePrefsPaths),
) -> Result<ProfileSet<QuantizeProfile>> {
    load_profile_set(
        dependencies,
        "object",
        BTreeMap::new(),
        |config: ObjectConfig| config.voxels.quantize.profiles,
    )
}
