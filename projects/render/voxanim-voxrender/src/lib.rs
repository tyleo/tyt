#![deny(rustdoc::broken_intra_doc_links)]

//! Shows the clips [`voxanim`] plays in [`voxrender`]'s scenes and, under
//! the `wgpu` feature, in `voxrender-wgpu`'s views. Each target errors on a
//! pose that shows a flipbook frame or drives a material.

// Public API

mod scene_pose;

pub use scene_pose::*;

// Optional API

#[cfg(feature = "wgpu")]
pub mod wgpu;

// Internal API

mod internal;

pub(crate) use internal::*;
