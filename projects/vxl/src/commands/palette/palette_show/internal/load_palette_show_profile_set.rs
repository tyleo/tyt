use crate::{
    ResolvePrefsPaths, Result,
    commands::{PaletteConfig, PaletteShowProfile},
    load_profile_set,
};
use std::collections::BTreeMap;
use ty_preferences::{Dependencies as PreferencesDependencies, ProfileSet};

/// The profiles `palette show` can apply: the `.vxlconfig` layers'
/// `palette.show.profiles`, the user's first and the working directory's last.
pub fn load_palette_show_profile_set(
    dependencies: &(impl PreferencesDependencies + ResolvePrefsPaths),
) -> Result<ProfileSet<PaletteShowProfile>> {
    load_profile_set(
        dependencies,
        "palette",
        BTreeMap::new(),
        |config: PaletteConfig| config.show.profiles,
    )
}
