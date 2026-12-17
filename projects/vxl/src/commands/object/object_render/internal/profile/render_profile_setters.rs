use std::collections::BTreeMap;

/// Which profile set each image and the pose of a stacked render profile.
#[derive(Debug)]
pub struct RenderProfileSetters {
    /// Each image's name beside the profile that set the image.
    pub(crate) images: BTreeMap<String, String>,

    /// The profile that set the pose, `None` when none did.
    pub(crate) pose: Option<String>,
}
