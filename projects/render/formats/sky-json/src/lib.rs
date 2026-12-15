#![deny(rustdoc::broken_intra_doc_links)]

// Public API

pub mod validation;

mod choose_sky;
mod sky_color;
mod sky_entry;
mod sky_json_background;
mod sky_json_cube;
mod sky_json_file;
mod sky_json_main;
mod sky_json_runtime_state;
mod sky_json_sky;
mod sky_json_sprite;
mod skyconfig_json_base;
mod skyconfig_json_file;
mod skyconfig_json_haze;
mod skyconfig_json_layer;
mod skyconfig_json_light;
mod skyconfig_json_main;
mod skyconfig_json_names;
mod skyconfig_json_palette;
mod skyconfig_json_panorama;
mod skyconfig_json_runtime_state;
mod skyconfig_json_sky;
mod skyconfig_json_sky_sprite;
mod skyconfig_json_sprite;
mod skyconfig_json_stop;

pub use choose_sky::*;
pub use sky_color::*;
pub use sky_entry::*;
pub use sky_json_background::*;
pub use sky_json_cube::*;
pub use sky_json_file::*;
pub use sky_json_main::*;
pub use sky_json_runtime_state::*;
pub use sky_json_sky::*;
pub use sky_json_sprite::*;
pub use skyconfig_json_base::*;
pub use skyconfig_json_file::*;
pub use skyconfig_json_haze::*;
pub use skyconfig_json_layer::*;
pub use skyconfig_json_light::*;
pub use skyconfig_json_main::*;
pub use skyconfig_json_names::*;
pub use skyconfig_json_palette::*;
pub use skyconfig_json_panorama::*;
pub use skyconfig_json_runtime_state::*;
pub use skyconfig_json_sky::*;
pub use skyconfig_json_sky_sprite::*;
pub use skyconfig_json_sprite::*;
pub use skyconfig_json_stop::*;

// Optional API

#[cfg(feature = "load")]
pub mod load;

// Internal API

mod hex_color;

pub(crate) use hex_color::*;
