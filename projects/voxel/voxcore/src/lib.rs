#![deny(rustdoc::broken_intra_doc_links)]

//! Core types for working with voxels.

// Public API

pub mod check;
pub mod material;

mod b_vox_clip;
mod b_vox_effective_property;
mod b_vox_hierarchy_node;
mod b_vox_layer;
mod b_vox_material;
mod b_vox_object;
mod b_vox_palette;
mod b_vox_property;
mod b_vox_value_pool;
mod b_vox_value_pool_value;
mod b_vox_voxel;
mod error;
mod hermite_range;
mod hermite_value;
mod result;
mod taken_ext;
mod vox_clip;
mod vox_clip_pose;
mod vox_effective_palette;
mod vox_effective_property;
mod vox_ext;
mod vox_flipbook_frame;
mod vox_flipbook_track;
mod vox_gc_remap;
mod vox_hierarchy_node;
mod vox_hierarchy_node_kind;
mod vox_interpolation;
mod vox_liveness;
mod vox_main;
mod vox_map;
mod vox_map_entry;
mod vox_material_value;
mod vox_node_field;
mod vox_object;
mod vox_palette;
mod vox_palette_track;
mod vox_palette_track_values;
mod vox_property;
mod vox_property_value;
mod vox_rigid_track;
mod vox_rigid_track_values;
mod vox_state;
mod vox_track_index;
mod vox_transform_field;
mod vox_value;
mod vox_value_column;
mod vox_value_pool;
mod vox_value_pool_values;

pub use b_vox_clip::*;
pub use b_vox_effective_property::*;
pub use b_vox_hierarchy_node::*;
pub use b_vox_layer::*;
pub use b_vox_material::*;
pub use b_vox_object::*;
pub use b_vox_palette::*;
pub use b_vox_property::*;
pub use b_vox_value_pool::*;
pub use b_vox_value_pool_value::*;
pub use b_vox_voxel::*;
pub use error::*;
pub use hermite_range::*;
pub use hermite_value::*;
pub use result::*;
pub use taken_ext::*;
pub use vox_clip::*;
pub use vox_clip_pose::*;
pub use vox_effective_palette::*;
pub use vox_effective_property::*;
pub use vox_ext::*;
pub use vox_flipbook_frame::*;
pub use vox_flipbook_track::*;
pub use vox_gc_remap::*;
pub use vox_hierarchy_node::*;
pub use vox_hierarchy_node_kind::*;
pub use vox_interpolation::*;
pub use vox_liveness::*;
pub use vox_main::*;
pub use vox_map::*;
pub use vox_map_entry::*;
pub use vox_material_value::*;
pub use vox_node_field::*;
pub use vox_object::*;
pub use vox_palette::*;
pub use vox_palette_track::*;
pub use vox_palette_track_values::*;
pub use vox_property::*;
pub use vox_property_value::*;
pub use vox_rigid_track::*;
pub use vox_rigid_track_values::*;
pub use vox_state::*;
pub use vox_track_index::*;
pub use vox_transform_field::*;
pub use vox_value::*;
pub use vox_value_column::*;
pub use vox_value_pool::*;
pub use vox_value_pool_values::*;

// Optional API

#[cfg(feature = "color")]
pub mod color;

#[cfg(feature = "fixtures")]
pub mod fixtures;

// Internal API

mod internal;

pub(crate) use internal::*;
