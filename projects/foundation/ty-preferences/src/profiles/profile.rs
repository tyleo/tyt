use crate::Description;

/// A profile that listings describe and a [`ProfileMerge`](crate::ProfileMerge)
/// merges.
pub trait Profile {
    /// The description the profile listings print beside the profile name.
    fn description(&self) -> Option<&Description>;

    /// The profiles the profile brings in whole, each with its imports, ahead
    /// of its own settings.
    fn based_on(&self) -> &[String];

    /// Each `*From` key the profile takes beside the profiles it lists there.
    /// A key brings in one part of each profile it lists.
    fn imports(&self) -> Vec<(&'static str, &[String])> {
        Vec::new()
    }
}
