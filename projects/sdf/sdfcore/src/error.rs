use crate::{
    BSdfClip, BSdfHierarchyNode, BSdfMaterial, BSdfObject, BSdfShades, SdfEntryId, SdfTrackIndex,
};
use branded_id::U32Id;
use std::{
    error::Error as StdError,
    fmt::{Display, Formatter, Result as FmtResult},
    num::NonZeroU32,
};

/// A rule an [`SdfState`](crate::SdfState) breaks.
#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    /// A flipbook lists one frame twice.
    FlipbookFrameRepeated {
        node_id: U32Id<BSdfHierarchyNode>,

        object_id: U32Id<BSdfObject>,
    },

    /// A flipbook rests on a frame past its last.
    FlipbookRestFrame {
        node_id: U32Id<BSdfHierarchyNode>,

        rest_frame: usize,

        frame_count: usize,
    },

    /// A flipbook track shows a frame past its flipbook's last.
    FlipbookTrackFrame {
        clip_id: U32Id<BSdfClip>,

        track: SdfTrackIndex,

        key: usize,

        frame: usize,

        frame_count: usize,
    },

    /// A flipbook track drives a node that is not a flipbook.
    FlipbookTrackNode {
        clip_id: U32Id<BSdfClip>,

        track: SdfTrackIndex,

        node_id: U32Id<BSdfHierarchyNode>,
    },

    /// A name points past the end of its table.
    NameMissing {
        table: &'static str,

        name: String,

        entry_id: SdfEntryId,
    },

    /// An entry holds a NaN or an infinity.
    NonFiniteNumber { entry_id: SdfEntryId, number: f64 },

    /// A palette track drives a shade, which follows its base material.
    PaletteTrackShade {
        clip_id: U32Id<BSdfClip>,

        track: SdfTrackIndex,

        material_id: U32Id<BSdfMaterial>,
    },

    /// An entry's reference points past the end of its table. A reference from
    /// `shapes3d`, `shapes2d`, or `nodes` into the same table also errors
    /// unless it points to an earlier entry.
    Reference {
        entry_id: SdfEntryId,

        referenced_entry_id: SdfEntryId,
    },

    /// An object in a `json` property or a palette track value holds one key
    /// twice.
    RepeatedMapKey { entry_id: SdfEntryId, key: String },

    /// A names table holds one name twice.
    RepeatedName { table: &'static str, name: String },

    /// A material holds one property name twice.
    RepeatedPropertyName {
        material_id: U32Id<BSdfMaterial>,

        name: String,
    },

    /// A rigid track drives a node that is not a root part's, a flipbook's, or
    /// a joint's.
    RigidTrackNode {
        clip_id: U32Id<BSdfClip>,

        track: SdfTrackIndex,

        node_id: U32Id<BSdfHierarchyNode>,
    },

    /// A root node sits in another node's children.
    RootNodeChild {
        node_id: U32Id<BSdfHierarchyNode>,

        parent_node_id: U32Id<BSdfHierarchyNode>,
    },

    /// A root node is past the end of `nodes`.
    RootNodeMissing { node_id: U32Id<BSdfHierarchyNode> },

    /// The root nodes list one node twice.
    RootNodeRepeated { node_id: U32Id<BSdfHierarchyNode> },

    /// A rotation track holds an angular velocity where a key's rotation goes,
    /// or a rotation where a cubic key's tangent goes. `tangent` says which
    /// place `value` takes.
    RotationTrackValue {
        clip_id: U32Id<BSdfClip>,

        track: SdfTrackIndex,

        value: usize,

        tangent: bool,
    },

    /// A shade's shades entry takes a base that does not come before the
    /// shade.
    ShadeBase {
        material_id: U32Id<BSdfMaterial>,

        shades_id: U32Id<BSdfShades>,

        base_id: U32Id<BSdfMaterial>,
    },

    /// A shade's index reaches its shades entry's count.
    ShadeIndex {
        material_id: U32Id<BSdfMaterial>,

        shades_id: U32Id<BSdfShades>,

        index: u32,

        count: NonZeroU32,
    },

    /// A table holds more entries than a `u32` id addresses.
    TooManyEntries { table: &'static str, length: usize },

    /// A track has no keys.
    TrackEmpty {
        clip_id: U32Id<BSdfClip>,

        track: SdfTrackIndex,
    },

    /// A track drives what an earlier track of its clip drives.
    TrackTargetRepeated {
        clip_id: U32Id<BSdfClip>,

        track: SdfTrackIndex,
    },

    /// A track's key times do not start at or after zero and strictly
    /// increase. `key` is the first key that breaks the order.
    TrackTime {
        clip_id: U32Id<BSdfClip>,

        track: SdfTrackIndex,

        key: usize,
    },

    /// A track's value count differs from what its keys and interpolation give.
    TrackValueCount {
        clip_id: U32Id<BSdfClip>,

        track: SdfTrackIndex,

        values: usize,

        expected: usize,
    },
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Error::FlipbookFrameRepeated { node_id, object_id } => write!(
                f,
                "flipbook nodes[{node_id}] lists the frame objects[{object_id}] twice"
            ),

            Error::FlipbookRestFrame {
                node_id,
                rest_frame,
                frame_count,
            } => write!(
                f,
                "flipbook nodes[{node_id}] rests on frame {rest_frame}, but it has {frame_count} \
                 frames"
            ),

            Error::FlipbookTrackFrame {
                clip_id,
                track,
                key,
                frame,
                frame_count,
            } => write!(
                f,
                "animations[{clip_id}].{track} key {key} shows frame {frame}, but its flipbook \
                 has {frame_count} frames"
            ),

            Error::FlipbookTrackNode {
                clip_id,
                track,
                node_id,
            } => write!(
                f,
                "animations[{clip_id}].{track} drives nodes[{node_id}], which is not a flipbook"
            ),

            Error::NameMissing {
                table,
                name,
                entry_id,
            } => write!(
                f,
                "names.{table} gives `{name}` to {entry_id}, past the end of {}",
                entry_id.table()
            ),

            Error::NonFiniteNumber { entry_id, number } => {
                write!(f, "{entry_id} holds the non-finite number {number}")
            }

            Error::PaletteTrackShade {
                clip_id,
                track,
                material_id,
            } => write!(
                f,
                "animations[{clip_id}].{track} drives the shade materials[{material_id}], which \
                 follows its base material"
            ),

            Error::Reference {
                entry_id,
                referenced_entry_id,
            } if entry_id.table() == referenced_entry_id.table() => write!(
                f,
                "{entry_id} references {referenced_entry_id}, which does not come before it"
            ),

            Error::Reference {
                entry_id,
                referenced_entry_id,
            } => write!(
                f,
                "{entry_id} references {referenced_entry_id}, past the end of {}",
                referenced_entry_id.table()
            ),

            Error::RepeatedMapKey { entry_id, key } => {
                write!(f, "{entry_id} holds the key `{key}` twice in one object")
            }

            Error::RepeatedName { table, name } => {
                write!(f, "names.{table} holds `{name}` twice")
            }

            Error::RepeatedPropertyName { material_id, name } => write!(
                f,
                "materials[{material_id}] holds the property `{name}` twice"
            ),

            Error::RigidTrackNode {
                clip_id,
                track,
                node_id,
            } => write!(
                f,
                "animations[{clip_id}].{track} drives nodes[{node_id}], which is not a root \
                 part, a flipbook, or a joint"
            ),

            Error::RootNodeChild {
                node_id,
                parent_node_id,
            } => write!(
                f,
                "root node nodes[{node_id}] sits in the children of nodes[{parent_node_id}]"
            ),

            Error::RootNodeMissing { node_id } => {
                write!(f, "root node nodes[{node_id}] is past the end of nodes")
            }

            Error::RootNodeRepeated { node_id } => {
                write!(f, "the root nodes list nodes[{node_id}] twice")
            }

            Error::RotationTrackValue {
                clip_id,
                track,
                value,
                tangent: true,
            } => write!(
                f,
                "animations[{clip_id}].{track} value {value} is a cubic key's tangent and must \
                 be an angular velocity"
            ),

            Error::RotationTrackValue {
                clip_id,
                track,
                value,
                tangent: false,
            } => write!(
                f,
                "animations[{clip_id}].{track} value {value} is a key's value and must be a \
                 rotation"
            ),

            Error::ShadeBase {
                material_id,
                shades_id,
                base_id,
            } => write!(
                f,
                "materials[{material_id}] takes a shade of shades[{shades_id}], whose base \
                 materials[{base_id}] does not come before it"
            ),

            Error::ShadeIndex {
                material_id,
                shades_id,
                index,
                count,
            } => write!(
                f,
                "materials[{material_id}] takes shade {index} of shades[{shades_id}], which \
                 holds {count}"
            ),

            Error::TooManyEntries { table, length } => write!(
                f,
                "{table} holds {length} entries, more than a u32 id addresses"
            ),

            Error::TrackEmpty { clip_id, track } => {
                write!(f, "animations[{clip_id}].{track} has no keys")
            }

            Error::TrackTargetRepeated { clip_id, track } => write!(
                f,
                "animations[{clip_id}].{track} drives what an earlier track of its clip drives"
            ),

            Error::TrackTime {
                clip_id,
                track,
                key,
            } => write!(
                f,
                "animations[{clip_id}].{track} key {key} breaks the time order, which starts at \
                 or after 0 and strictly increases"
            ),

            Error::TrackValueCount {
                clip_id,
                track,
                values,
                expected,
            } => write!(
                f,
                "animations[{clip_id}].{track} holds {values} values, but its keys and \
                 interpolation take {expected}"
            ),
        }
    }
}

impl StdError for Error {}
