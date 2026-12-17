#![deny(rustdoc::broken_intra_doc_links)]

//! The realtime GPU renderer for `voxrender`'s render contract, through
//! wgpu: a view of a scene of tiles, the models it loads, and their baked
//! files. A view draws on a device its caller opens.

// Public API

mod b_tile_object;
mod box_view;
mod box_view_shader;
mod dense_cells;
mod error;
mod eye_texture;
mod frame_budget;
mod gated_queue;
mod gpu;
mod grid_walk_wgsl;
mod hit_trace;
mod integer_walk_wgsl;
mod lamp_shading;
mod late_frames;
mod model_bake;
mod model_scene;
mod model_tiles;
mod model_view;
mod pixel_hit;
mod placement_bytes;
mod result;
mod saved_pipelines;
mod shader_lights;
mod stale_bake;
mod tile_mover;
mod tile_scene;
mod view_eye;
mod view_history;
mod view_image;
mod view_options;
mod view_target;

pub use b_tile_object::*;
pub use box_view::*;
pub use box_view_shader::*;
pub use dense_cells::*;
pub use error::*;
pub use eye_texture::*;
pub use frame_budget::*;
pub use gated_queue::*;
pub use gpu::*;
pub use grid_walk_wgsl::*;
pub use hit_trace::*;
pub use integer_walk_wgsl::*;
pub use lamp_shading::*;
pub use late_frames::*;
pub use model_bake::*;
pub use model_scene::*;
pub use model_tiles::*;
pub use model_view::*;
pub use pixel_hit::*;
pub use placement_bytes::*;
pub use result::*;
pub use saved_pipelines::*;
pub use shader_lights::*;
pub use stale_bake::*;
pub use tile_mover::*;
pub use tile_scene::*;
pub use view_eye::*;
pub use view_history::*;
pub use view_image::*;
pub use view_options::*;
pub use view_target::*;

// Optional API

#[cfg(any(test, feature = "fixtures"))]
pub mod fixtures;

#[cfg(any(test, feature = "checks"))]
pub mod checks;

// Internal API

mod b_object_tile;
mod b_tile_placement;
mod b_view_box;
mod b_view_page;
mod bake_head;
mod bake_reader;
mod bake_writer;
mod bounds_around;
mod box_bindings;
mod box_bloom;
mod box_corners;
mod box_crosser;
mod box_draw;
mod box_faces;
mod box_grid;
mod box_hide;
mod box_lists;
mod box_order;
mod box_part;
mod box_run;
mod box_sorter;
mod box_words;
mod built_parts;
mod caster_tiles;
mod cell_box;
mod cell_grid;
mod detail_tree;
mod eye_field;
mod face_shadow;
mod fill_casters;
mod fill_scene;
mod glass_tile;
mod glass_tiles;
mod hit_parts;
mod lamp_bake;
mod lamp_bake_tile;
mod lamp_fill;
mod lamp_layout;
mod lamp_tile;
mod lit_buffers;
mod lit_fill;
mod lit_layout;
mod lit_page;
mod lit_runs;
mod live_boxes;
mod load_threads;
mod map_readback;
mod map_threads;
mod mask_tile;
mod model_rig;
mod mover_box;
mod mover_fill;
mod mover_tlas;
mod object_copies;
mod object_quads;
mod object_tiles;
mod pass_terms;
mod placed_box;
mod placed_bytes;
mod push_i32s;
mod quad_tlas;
mod raster_index;
mod sight_cover;
mod solid_slabs;
mod sort_keys;
mod sorted_boxes;
mod squared_distance;
mod still_map;
mod storage_words;
mod tile_box;
mod tile_cell;
mod tile_masks;
mod tile_placement;
mod tile_quads;
mod tile_size;
mod tlas_build;
mod tlas_rows;
mod to_word;
mod view_boxes;
mod view_lamp;
mod view_lights;
mod view_materials;
mod view_movers;
mod view_pages;
mod view_parts;
mod view_sky;
mod world_box;
mod world_to_clip;

pub(crate) use b_object_tile::*;
pub(crate) use b_tile_placement::*;
pub(crate) use b_view_box::*;
pub(crate) use b_view_page::*;
pub(crate) use bake_head::*;
pub(crate) use bake_reader::*;
pub(crate) use bake_writer::*;
pub(crate) use bounds_around::*;
pub(crate) use box_bindings::*;
pub(crate) use box_bloom::*;
pub(crate) use box_corners::*;
pub(crate) use box_crosser::*;
pub(crate) use box_draw::*;
pub(crate) use box_faces::*;
pub(crate) use box_grid::*;
pub(crate) use box_hide::*;
pub(crate) use box_lists::*;
pub(crate) use box_order::*;
pub(crate) use box_part::*;
pub(crate) use box_run::*;
pub(crate) use box_sorter::*;
pub(crate) use box_words::*;
pub(crate) use built_parts::*;
pub(crate) use caster_tiles::*;
pub(crate) use cell_box::*;
pub(crate) use cell_grid::*;
pub(crate) use detail_tree::*;
pub(crate) use eye_field::*;
pub(crate) use face_shadow::*;
pub(crate) use fill_casters::*;
pub(crate) use fill_scene::*;
pub(crate) use glass_tile::*;
pub(crate) use glass_tiles::*;
pub(crate) use hit_parts::*;
pub(crate) use lamp_bake::*;
pub(crate) use lamp_bake_tile::*;
pub(crate) use lamp_fill::*;
pub(crate) use lamp_layout::*;
pub(crate) use lamp_tile::*;
pub(crate) use lit_buffers::*;
pub(crate) use lit_fill::*;
pub(crate) use lit_layout::*;
pub(crate) use lit_page::*;
pub(crate) use lit_runs::*;
pub(crate) use live_boxes::*;
pub(crate) use load_threads::*;
pub(crate) use map_readback::*;
pub(crate) use map_threads::*;
pub(crate) use mask_tile::*;
pub(crate) use model_rig::*;
pub(crate) use mover_box::*;
pub(crate) use mover_fill::*;
pub(crate) use mover_tlas::*;
pub(crate) use object_copies::*;
pub(crate) use object_quads::*;
pub(crate) use object_tiles::*;
pub(crate) use pass_terms::*;
pub(crate) use placed_box::*;
pub(crate) use placed_bytes::*;
pub(crate) use push_i32s::*;
pub(crate) use quad_tlas::*;
pub(crate) use raster_index::*;
pub(crate) use sight_cover::*;
pub(crate) use solid_slabs::*;
pub(crate) use sort_keys::*;
pub(crate) use sorted_boxes::*;
pub(crate) use squared_distance::*;
pub(crate) use still_map::*;
pub(crate) use storage_words::*;
pub(crate) use tile_box::*;
pub(crate) use tile_cell::*;
pub(crate) use tile_masks::*;
pub(crate) use tile_placement::*;
pub(crate) use tile_quads::*;
pub(crate) use tile_size::*;
pub(crate) use tlas_build::*;
pub(crate) use tlas_rows::*;
pub(crate) use to_word::*;
pub(crate) use view_boxes::*;
pub(crate) use view_lamp::*;
pub(crate) use view_lights::*;
pub(crate) use view_materials::*;
pub(crate) use view_movers::*;
pub(crate) use view_pages::*;
pub(crate) use view_parts::*;
pub(crate) use view_sky::*;
pub(crate) use world_box::*;
pub(crate) use world_to_clip::*;

// Test support

#[cfg(test)]
mod row_fields;
#[cfg(test)]
mod row_lists;

#[cfg(test)]
pub(crate) use row_fields::*;
#[cfg(test)]
pub(crate) use row_lists::*;
