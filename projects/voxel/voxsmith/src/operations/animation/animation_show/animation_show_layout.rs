/// How [`animation_show`](crate::operations::animation::animation_show()) lays
/// out the clips.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AnimationShowLayout {
    /// Indented tree, one clip per branch.
    BoxHierarchy,

    /// Compact, single-line JSON.
    JsonCompact,

    /// Pretty-printed, multi-line JSON.
    JsonPretty,
}
