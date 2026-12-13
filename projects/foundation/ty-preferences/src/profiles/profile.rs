use crate::ProfileDescription;

/// A profile that listings can describe.
pub trait Profile {
    /// The description the profile listings print beside the profile name.
    fn description(&self) -> Option<&ProfileDescription>;
}
