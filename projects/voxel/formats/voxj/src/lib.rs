#![deny(rustdoc::broken_intra_doc_links)]

// Public API

pub mod dependencies;
pub mod objects;
pub mod validation;

mod voxj_clip;
mod voxj_edit_object;
mod voxj_edit_state;
mod voxj_file;
mod voxj_flipbook_track;
mod voxj_hierarchy_node;
mod voxj_interpolation;
mod voxj_main;
mod voxj_map;
mod voxj_map_entry;
mod voxj_object;
mod voxj_palette;
mod voxj_palette_track;
mod voxj_palette_track_value;
mod voxj_position_block;
mod voxj_property;
mod voxj_rigid_track;
mod voxj_runtime_state;
mod voxj_sample_block;
mod voxj_transform;
mod voxj_value;
mod voxj_value_pool;
mod voxj_version;

pub use dependencies::*;
pub use voxj_clip::*;
pub use voxj_edit_object::*;
pub use voxj_edit_state::*;
pub use voxj_file::*;
pub use voxj_flipbook_track::*;
pub use voxj_hierarchy_node::*;
pub use voxj_interpolation::*;
pub use voxj_main::*;
pub use voxj_map::*;
pub use voxj_map_entry::*;
pub use voxj_object::*;
pub use voxj_palette::*;
pub use voxj_palette_track::*;
pub use voxj_palette_track_value::*;
pub use voxj_position_block::*;
pub use voxj_property::*;
pub use voxj_rigid_track::*;
pub use voxj_runtime_state::*;
pub use voxj_sample_block::*;
pub use voxj_transform::*;
pub use voxj_value::*;
pub use voxj_value_pool::*;
pub use voxj_version::*;

// Internal API

mod max_int_magnitude;

pub(crate) use max_int_magnitude::*;

#[cfg(feature = "serde")]
mod internal;

#[cfg(feature = "serde")]
pub(crate) use internal::*;

// Test support

#[cfg(test)]
mod test;
