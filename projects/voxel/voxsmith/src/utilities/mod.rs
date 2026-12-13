//! Helpers the operations share.

// Public API

mod check_material_range;
mod fill_mode;
mod flatten_mode;
mod grid_resolution;
mod id_selector;
mod placing_nodes;
mod property_names;
mod resolution_reference;
mod resolve_palette_selectors;
mod select_clips;
mod select_nodes;
mod select_objects;
mod vector_component;
mod voxel_frame;

pub use check_material_range::*;
pub use fill_mode::*;
pub use flatten_mode::*;
pub use grid_resolution::*;
pub use id_selector::*;
pub use placing_nodes::*;
pub use property_names::*;
pub use resolution_reference::*;
pub use resolve_palette_selectors::*;
pub use select_clips::*;
pub use select_nodes::*;
pub use select_objects::*;
pub use vector_component::*;
pub use voxel_frame::*;

// Optional API

#[cfg(any(feature = "object", feature = "palette"))]
mod quantize;

#[cfg(any(feature = "object", feature = "palette"))]
pub use quantize::*;

// Internal API

#[cfg(any(feature = "node", feature = "object", feature = "vox_doc"))]
mod check_nodes_unanimated;

#[cfg(any(feature = "node", feature = "object", feature = "vox_doc"))]
pub(crate) use check_nodes_unanimated::*;

mod is_node_path_match;
mod node_path;
mod node_paths;
mod object_paths;

pub(crate) use is_node_path_match::*;
pub(crate) use node_path::*;
pub(crate) use node_paths::*;
pub(crate) use object_paths::*;

#[cfg(any(feature = "object", feature = "palette"))]
mod property_value;

#[cfg(any(feature = "object", feature = "palette"))]
pub(crate) use property_value::*;

#[cfg(any(feature = "object", feature = "palette"))]
mod property_value_pool;

#[cfg(any(feature = "object", feature = "palette"))]
pub(crate) use property_value_pool::*;

#[cfg(any(feature = "object", feature = "palette"))]
mod value_pool_kind_name;

#[cfg(any(feature = "object", feature = "palette"))]
pub(crate) use value_pool_kind_name::*;

#[cfg(any(feature = "animation", feature = "palette"))]
mod vox_value_to_json;

#[cfg(any(feature = "animation", feature = "palette"))]
pub(crate) use vox_value_to_json::*;

#[cfg(feature = "palette")]
mod drawn_value_ids;

#[cfg(feature = "palette")]
pub(crate) use drawn_value_ids::*;
