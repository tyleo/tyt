//! Validates a parsed [`SkyJsonFile`](crate::SkyJsonFile) or
//! [`SkyconfigJsonFile`](crate::SkyconfigJsonFile) against its format's rules
//! for references and ranges.

// Public API

mod error;
mod result;
mod validate_sky_json_file;
mod validate_sky_json_sky;
mod validate_skyconfig_json_file;

pub use error::*;
pub use result::*;
pub use validate_sky_json_file::*;
pub use validate_sky_json_sky::*;
pub use validate_skyconfig_json_file::*;
