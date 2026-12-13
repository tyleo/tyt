use crate::{
    ResolvePrefsPaths, Result,
    commands::{PaletteConfig, PaletteEditProfile},
    load_profile_set,
};
use std::collections::BTreeMap;
use ty_preferences::{Dependencies as PreferencesDependencies, ProfileSet};

/// The profiles `palette edit` can apply: the `.vxlconfig` layers'
/// `palette.edit.profiles`, the user's first and the working directory's last.
pub fn load_palette_edit_profile_set(
    dependencies: &(impl PreferencesDependencies + ResolvePrefsPaths),
) -> Result<ProfileSet<PaletteEditProfile>> {
    load_profile_set(
        dependencies,
        "palette",
        BTreeMap::new(),
        |config: PaletteConfig| config.edit.profiles,
    )
}
