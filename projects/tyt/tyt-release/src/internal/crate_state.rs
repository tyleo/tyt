/// What changed in a crate since its last release.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CrateState {
    /// The crate has no `crate@version` tag.
    New,

    /// A packaged file differs from the tag.
    Changed,

    /// No packaged file differs from the tag.
    Same,
}
