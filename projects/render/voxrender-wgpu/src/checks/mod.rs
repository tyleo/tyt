//! Checks of the renderer's views and lit words against `voxrender-cpu`.

// Public API

mod lit_check;
mod move_check;
mod view_check;

pub use lit_check::*;
pub use move_check::*;
pub use view_check::*;

// Internal API

mod lattice_light;
mod lit_corners;

pub(crate) use lattice_light::*;
pub(crate) use lit_corners::*;

// Test support

#[cfg(test)]
mod corner_across;
#[cfg(test)]
mod reference_hits;

#[cfg(test)]
pub(crate) use corner_across::*;
#[cfg(test)]
pub(crate) use reference_hits::*;
