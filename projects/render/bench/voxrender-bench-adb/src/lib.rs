//! Times the voxrender bench's Quest app over adb with the headset off the
//! face. tyt's `dev quest` commands wrap these. The caller supplies the
//! commands' side effects through a [`Dependencies`].

// Public API

pub mod commands;

mod dependencies;
mod error;
mod line_stream;
mod property_setting;
mod result;
mod voxrender_bench_adb;

pub use dependencies::*;
pub use error::*;
pub use line_stream::*;
pub use property_setting::*;
pub use result::*;
pub use voxrender_bench_adb::*;

// Optional API

#[cfg(feature = "impl")]
mod dependencies_impl;
#[cfg(feature = "impl")]
pub use dependencies_impl::*;

// Internal API

mod internal;
pub(crate) use internal::*;
