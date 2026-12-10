/// What [`load()`](crate::load()) does beside reading the document.
#[derive(Clone, Copy, Debug, Default)]
pub struct LoadOptions {
    /// Embeds each font the document reads from a file or an installed face.
    /// A font file's path resolves against the document's directory.
    pub embed_fonts: bool,
}
