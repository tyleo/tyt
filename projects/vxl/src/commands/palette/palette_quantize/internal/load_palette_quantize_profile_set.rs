use crate::{
    ProfileSet, QuantizeProfile, ResolvePrefsPaths, Result, commands::PaletteConfig,
    load_profile_set,
};
use std::collections::BTreeMap;
use ty_preferences::Dependencies as PreferencesDependencies;

/// The profiles `palette quantize` can apply: the `.vxlconfig` layers'
/// `palette.quantize.profiles`, the user's first and the working directory's
/// last.
pub fn load_palette_quantize_profile_set(
    dependencies: &(impl PreferencesDependencies + ResolvePrefsPaths),
) -> Result<ProfileSet<QuantizeProfile>> {
    load_profile_set(
        dependencies,
        "palette",
        BTreeMap::new(),
        |config: PaletteConfig| config.quantize.profiles,
    )
}
