/// How [`animation_list`](crate::operations::animation::animation_list()) lays
/// out the listing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AnimationListLayout {
    /// Indented tree, one clip per branch.
    BoxHierarchy,

    /// An `animations` line over one aligned record table drawn with box
    /// glyphs, one row per clip.
    BoxTables,

    /// Compact, single-line JSON.
    JsonCompact,

    /// Pretty-printed, multi-line JSON.
    JsonPretty,

    /// An `# animations` heading over one aligned record table, one row per
    /// clip.
    MdTables,
}
