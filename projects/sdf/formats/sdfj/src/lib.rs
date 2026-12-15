#![deny(rustdoc::broken_intra_doc_links)]

//! Core types for the SDF Json (`.sdfj`) format. A document records a model's
//! calls as JSON tables whose entries reference each other by index.
//!
//! The types are the data model, with optional `serde` support behind the
//! `serde` feature. A parse checks the keys and kinds each entry holds and
//! leaves the references to the reader. A write errors on a NaN, an infinity,
//! or a repeated object key.

// Public API

mod sdfj_axes2d;
mod sdfj_axes3d;
mod sdfj_axis;
mod sdfj_axis_rotation;
mod sdfj_border;
mod sdfj_caps;
mod sdfj_clip;
mod sdfj_file;
mod sdfj_flipbook_track;
mod sdfj_font;
mod sdfj_font_data;
mod sdfj_glyph;
mod sdfj_glyph_contour;
mod sdfj_glyph_segment;
mod sdfj_hierarchy_node;
mod sdfj_interpolation;
mod sdfj_main;
mod sdfj_map;
mod sdfj_map_entry;
mod sdfj_material;
mod sdfj_names;
mod sdfj_object;
mod sdfj_palette_track;
mod sdfj_palette_track_value;
mod sdfj_pattern;
mod sdfj_property_value;
mod sdfj_rect_corners;
mod sdfj_rigid_track;
mod sdfj_rotation_track_value;
mod sdfj_runtime_state;
mod sdfj_shades;
mod sdfj_shape2d;
mod sdfj_shape3d;
mod sdfj_side;
mod sdfj_spline_curve;
mod sdfj_step;
mod sdfj_step_material;
mod sdfj_step_onto;
mod sdfj_step_within;
mod sdfj_text_align;
mod sdfj_torus_ring;
mod sdfj_value;
mod sdfj_version;

pub use sdfj_axes2d::*;
pub use sdfj_axes3d::*;
pub use sdfj_axis::*;
pub use sdfj_axis_rotation::*;
pub use sdfj_border::*;
pub use sdfj_caps::*;
pub use sdfj_clip::*;
pub use sdfj_file::*;
pub use sdfj_flipbook_track::*;
pub use sdfj_font::*;
pub use sdfj_font_data::*;
pub use sdfj_glyph::*;
pub use sdfj_glyph_contour::*;
pub use sdfj_glyph_segment::*;
pub use sdfj_hierarchy_node::*;
pub use sdfj_interpolation::*;
pub use sdfj_main::*;
pub use sdfj_map::*;
pub use sdfj_map_entry::*;
pub use sdfj_material::*;
pub use sdfj_names::*;
pub use sdfj_object::*;
pub use sdfj_palette_track::*;
pub use sdfj_palette_track_value::*;
pub use sdfj_pattern::*;
pub use sdfj_property_value::*;
pub use sdfj_rect_corners::*;
pub use sdfj_rigid_track::*;
pub use sdfj_rotation_track_value::*;
pub use sdfj_runtime_state::*;
pub use sdfj_shades::*;
pub use sdfj_shape2d::*;
pub use sdfj_shape3d::*;
pub use sdfj_side::*;
pub use sdfj_spline_curve::*;
pub use sdfj_step::*;
pub use sdfj_step_material::*;
pub use sdfj_step_onto::*;
pub use sdfj_step_within::*;
pub use sdfj_text_align::*;
pub use sdfj_torus_ring::*;
pub use sdfj_value::*;
pub use sdfj_version::*;

// Internal API

#[cfg(feature = "serde")]
mod find_non_finite;
#[cfg(feature = "serde")]
mod finite;
#[cfg(feature = "serde")]
mod four_octaves;
#[cfg(feature = "serde")]
mod linear_interpolation;
#[cfg(feature = "serde")]
mod y_axis;

#[cfg(feature = "serde")]
pub(crate) use find_non_finite::*;
#[cfg(feature = "serde")]
pub(crate) use finite::*;
#[cfg(feature = "serde")]
pub(crate) use four_octaves::*;
#[cfg(feature = "serde")]
pub(crate) use linear_interpolation::*;
#[cfg(feature = "serde")]
pub(crate) use y_axis::*;
