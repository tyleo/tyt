// Internal API

mod clamp_index;
mod for_each_neighbor;
mod grid_space;
mod mesh_input;
mod mesh_input_from_mesh_main;
mod mesh_triangle;
mod placed_object;
mod placed_primitive;
mod sample_material;
mod texture_slot;
mod texture_slots;
mod triangle_bounds;
mod voxel_grid;
mod voxel_material;
mod voxelize_mesh;
mod voxelize_triangles;

pub(crate) use clamp_index::*;
pub(crate) use for_each_neighbor::*;
pub(crate) use grid_space::*;
pub(crate) use mesh_input::*;
pub(crate) use mesh_input_from_mesh_main::*;
pub(crate) use mesh_triangle::*;
pub(crate) use placed_object::*;
pub(crate) use placed_primitive::*;
pub(crate) use sample_material::*;
pub(crate) use texture_slot::*;
pub(crate) use texture_slots::*;
pub(crate) use triangle_bounds::*;
pub(crate) use voxel_grid::*;
pub(crate) use voxel_material::*;
pub(crate) use voxelize_mesh::*;
pub(crate) use voxelize_triangles::*;

// Test support

#[cfg(test)]
mod test;

#[cfg(test)]
pub(crate) use test::*;
