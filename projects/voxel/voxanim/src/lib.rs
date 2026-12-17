#![deny(rustdoc::broken_intra_doc_links)]

//! Plays the clips of a voxel document.

// Public API

pub mod dependencies;

mod clip_player;
mod error;
mod result;

pub use clip_player::*;
pub use dependencies::*;
pub use error::*;
pub use result::*;
