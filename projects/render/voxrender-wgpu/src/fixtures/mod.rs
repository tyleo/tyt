//! The scenes the renderer's tests and benchmarks draw: `voxrender`'s golden
//! and precision scenes, and the research's bench scenes.

// Public API

mod bench_scene;
mod eye_view;

pub use bench_scene::*;
pub use eye_view::*;

// Internal API

mod art_room_scene;
mod bench_scenes;
mod bush_interior_scene;
mod cell_noise;
mod city_scene;
mod fitted_view;
mod foliage_scene;
mod grazing_floor_scene;
mod greenhouse_scene;
mod outdoor_lights;
mod painted_object;
mod place_object;
mod retain_matte;
mod retain_next_object;

pub(crate) use art_room_scene::*;
pub(crate) use bench_scenes::*;
pub(crate) use bush_interior_scene::*;
pub(crate) use cell_noise::*;
pub(crate) use city_scene::*;
pub(crate) use fitted_view::*;
pub(crate) use foliage_scene::*;
pub(crate) use grazing_floor_scene::*;
pub(crate) use greenhouse_scene::*;
pub(crate) use outdoor_lights::*;
pub(crate) use painted_object::*;
pub(crate) use place_object::*;
pub(crate) use retain_matte::*;
pub(crate) use retain_next_object::*;
