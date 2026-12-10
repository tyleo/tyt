//! The side effects the trial operations perform, injected so they run over
//! any filesystem and processes. [`DependenciesImpl`], behind the `impl`
//! feature, binds the real ones.

// Public API

#[allow(clippy::module_inception)]
mod dependencies;
mod file_stat;
mod program_output;
mod session_command;

pub use dependencies::*;
pub use file_stat::*;
pub use program_output::*;
pub use session_command::*;

// Optional API

#[cfg(feature = "impl")]
mod dependencies_impl;
#[cfg(feature = "impl")]
pub use dependencies_impl::*;
