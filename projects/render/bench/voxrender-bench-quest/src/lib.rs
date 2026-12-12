//! voxrender-bench's headset view and model gallery as a Meta Quest OpenXR
//! app. The crate builds only for Android.

#![cfg(target_os = "android")]

// Internal API

mod android_main;
mod check_xr;
mod cpu_times;
mod error;
mod eye_image;
mod eye_swapchain;
mod frame_times;
mod gallery_input;
mod getprop;
mod pin_watch;
mod probe_focal_lengths;
mod probe_gpu;
mod probe_indirect;
mod probe_pipelines;
mod probe_session;
mod probe_system;
mod probe_visibility_mask;
mod result;
mod run_options;
mod xr_app;
mod xr_frame;
mod xr_frames;
mod xr_gpu;
mod xr_system;

pub(crate) use check_xr::*;
pub(crate) use cpu_times::*;
pub(crate) use error::*;
pub(crate) use eye_image::*;
pub(crate) use eye_swapchain::*;
pub(crate) use frame_times::*;
pub(crate) use gallery_input::*;
pub(crate) use getprop::*;
pub(crate) use pin_watch::*;
pub(crate) use probe_focal_lengths::*;
pub(crate) use probe_gpu::*;
pub(crate) use probe_indirect::*;
pub(crate) use probe_pipelines::*;
pub(crate) use probe_session::*;
pub(crate) use probe_system::*;
pub(crate) use probe_visibility_mask::*;
pub(crate) use result::*;
pub(crate) use run_options::*;
pub(crate) use xr_app::*;
pub(crate) use xr_frame::*;
pub(crate) use xr_frames::*;
pub(crate) use xr_gpu::*;
pub(crate) use xr_system::*;
