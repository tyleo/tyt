use crate::Result;
use ty_preferences::{Profile, ProfileMerge, ProfileSet};

/// The profile `name`, which `--profile` asks for, merged with its bases into
/// one profile. `overlay` copies a landed profile's settings whose claims
/// stand.
pub fn merge_profile<P: Profile + Default>(
    profiles: &ProfileSet<P>,
    name: &str,
    overlay: impl Fn(&mut P, &str, &P, &mut ProfileMerge<'_, P>),
) -> Result<P> {
    let mut merge = ProfileMerge::new(profiles);
    let mut merged = P::default();

    for (landed, profile) in merge.land("--profile", name, None)? {
        overlay(&mut merged, &landed, profile, &mut merge);
    }

    merge.finish()?;

    Ok(merged)
}
