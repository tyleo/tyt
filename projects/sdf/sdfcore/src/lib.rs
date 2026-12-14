#![deny(rustdoc::broken_intra_doc_links)]

//! Core types for signed distance field models.
//!
//! An [`SdfState`] holds a model's tables, one per kind of value a model can
//! share. Entries reference each other by branded id. [`SdfMain::new`]
//! validates a state against the rules a document follows. A reader of an
//! [`SdfMain`] can trust every id it meets.

// Public API

mod b_sdf_clip;
mod b_sdf_font;
mod b_sdf_hierarchy_node;
mod b_sdf_material;
mod b_sdf_object;
mod b_sdf_pattern;
mod b_sdf_shades;
mod b_sdf_shape2d;
mod b_sdf_shape3d;
mod b_sdf_step;
mod error;
mod result;
mod sdf_axes2d;
mod sdf_axes3d;
mod sdf_axis_rotation;
mod sdf_border;
mod sdf_caps;
mod sdf_clip;
mod sdf_entry_id;
mod sdf_flipbook_track;
mod sdf_font;
mod sdf_font_data;
mod sdf_glyph;
mod sdf_glyph_contour;
mod sdf_glyph_segment;
mod sdf_hierarchy_node;
mod sdf_hierarchy_node_kind;
mod sdf_interpolation;
mod sdf_main;
mod sdf_map;
mod sdf_map_entry;
mod sdf_material;
mod sdf_names;
mod sdf_object;
mod sdf_palette_track;
mod sdf_palette_track_value;
mod sdf_pattern;
mod sdf_property;
mod sdf_property_value;
mod sdf_rect_corners;
mod sdf_rigid_track;
mod sdf_rigid_track_values;
mod sdf_rotation_track_value;
mod sdf_shades;
mod sdf_shape2d;
mod sdf_shape3d;
mod sdf_side;
mod sdf_spline_curve;
mod sdf_state;
mod sdf_step;
mod sdf_step_material;
mod sdf_step_onto;
mod sdf_step_within;
mod sdf_text_align;
mod sdf_torus_ring;
mod sdf_track_index;
mod sdf_value;

pub use b_sdf_clip::*;
pub use b_sdf_font::*;
pub use b_sdf_hierarchy_node::*;
pub use b_sdf_material::*;
pub use b_sdf_object::*;
pub use b_sdf_pattern::*;
pub use b_sdf_shades::*;
pub use b_sdf_shape2d::*;
pub use b_sdf_shape3d::*;
pub use b_sdf_step::*;
pub use error::*;
pub use result::*;
pub use sdf_axes2d::*;
pub use sdf_axes3d::*;
pub use sdf_axis_rotation::*;
pub use sdf_border::*;
pub use sdf_caps::*;
pub use sdf_clip::*;
pub use sdf_entry_id::*;
pub use sdf_flipbook_track::*;
pub use sdf_font::*;
pub use sdf_font_data::*;
pub use sdf_glyph::*;
pub use sdf_glyph_contour::*;
pub use sdf_glyph_segment::*;
pub use sdf_hierarchy_node::*;
pub use sdf_hierarchy_node_kind::*;
pub use sdf_interpolation::*;
pub use sdf_main::*;
pub use sdf_map::*;
pub use sdf_map_entry::*;
pub use sdf_material::*;
pub use sdf_names::*;
pub use sdf_object::*;
pub use sdf_palette_track::*;
pub use sdf_palette_track_value::*;
pub use sdf_pattern::*;
pub use sdf_property::*;
pub use sdf_property_value::*;
pub use sdf_rect_corners::*;
pub use sdf_rigid_track::*;
pub use sdf_rigid_track_values::*;
pub use sdf_rotation_track_value::*;
pub use sdf_shades::*;
pub use sdf_shape2d::*;
pub use sdf_shape3d::*;
pub use sdf_side::*;
pub use sdf_spline_curve::*;
pub use sdf_state::*;
pub use sdf_step::*;
pub use sdf_step_material::*;
pub use sdf_step_onto::*;
pub use sdf_step_within::*;
pub use sdf_text_align::*;
pub use sdf_torus_ring::*;
pub use sdf_track_index::*;
pub use sdf_value::*;
