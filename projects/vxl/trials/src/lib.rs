#![deny(rustdoc::broken_intra_doc_links)]

//! The voxel-modeling trial harness. Each prompt in the repository's
//! `projects/vxl/trials/prompts.json` runs twice in fresh headless Claude Code
//! sessions with the vxl-model skill. These operations set a round up, run and
//! record its sessions, judge the models blind, and build its pages. vxl's
//! `trials` commands wrap them behind its `dev` feature.
//! The caller supplies the operations' side effects through `dependencies`.
//! [`DependenciesImpl`](dependencies::DependenciesImpl), behind the `impl`
//! feature, binds them.

// Public API

pub mod dependencies;

mod archive_round;
mod arm_options;
mod blind_views;
mod blind_views_options;
mod build_gallery;
mod build_viewer;
mod error;
mod judge_stats;
mod judge_stats_options;
mod list_items;
mod print_errors;
mod print_transcript;
mod process_metrics;
mod result;
mod run_trial;
mod setup_options;
mod setup_round;
mod snapshot;
mod trust_slots;
mod wait_trial;

pub use archive_round::*;
pub use arm_options::*;
pub use blind_views::*;
pub use blind_views_options::*;
pub use build_gallery::*;
pub use build_viewer::*;
pub use error::*;
pub use judge_stats::*;
pub use judge_stats_options::*;
pub use list_items::*;
pub use print_errors::*;
pub use print_transcript::*;
pub use process_metrics::*;
pub use result::*;
pub use run_trial::*;
pub use setup_options::*;
pub use setup_round::*;
pub use snapshot::*;
pub use trust_slots::*;
pub use wait_trial::*;

// Internal API

mod internal;
pub(crate) use internal::*;
