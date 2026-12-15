use bytemuck::{Pod, Zeroable};

/// The start of a baked file: what tells a load whether the file serves
/// it, and where the file's parts lie.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
pub struct BakeHead {
    /// [`MAGIC`](Self::MAGIC).
    pub magic: [u8; 8],

    /// The [`VERSION`](Self::VERSION) of the format the file holds. The
    /// magic and the version keep their places in every version.
    pub version: u32,

    /// One where the scene keeps glass, and zero where it keeps none.
    pub glass: u32,

    /// One where the scene keeps coarser copies, and zero where it keeps
    /// none.
    pub coarser: u32,

    /// Which quads the file holds: [`NO_QUADS`](Self::NO_QUADS),
    /// [`REACHED_QUADS`](Self::REACHED_QUADS), or
    /// [`EVERY_QUAD`](Self::EVERY_QUAD).
    pub quad_kind: u32,

    /// The bytes of the model's document.
    pub model_bytes: u64,

    /// A key of the document's bytes, which changes when they do.
    pub model_key: u64,

    /// The world bounds of the model's live voxels: their center, then
    /// their extents.
    pub bounds: [f64; 6],

    /// The unit direction toward the sun whose shadows the lit words hold,
    /// or zero where the sun casts none.
    pub sun: [f64; 3],

    /// The bytes of the file.
    pub bytes: u64,

    /// Where the lit words start in the file.
    pub lit_start: u64,

    /// Where the quads start in the file, for a file that holds some.
    pub quad_start: u64,
}

impl BakeHead {
    /// The bytes every baked file starts with.
    pub const MAGIC: [u8; 8] = *b"voxbake\0";

    /// The version of the format this build writes and reads. It goes up
    /// with any change to what a file holds or to how a view reads it: the
    /// file's layout, a tile's words, a lit word, or a quad.
    pub const VERSION: u32 = 1;

    /// The file holds no quad.
    pub const NO_QUADS: u32 = 0;

    /// The file holds the quads a mirror ray can meet.
    pub const REACHED_QUADS: u32 = 1;

    /// The file holds every quad.
    pub const EVERY_QUAD: u32 = 2;
}
