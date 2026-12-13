use crate::{GatedQueue, SavedPipelines};
use wgpu::{AdapterInfo, Device};

/// The GPU device a view draws on. Clones share the device.
#[derive(Clone)]
pub struct Gpu {
    /// The adapter the device runs on.
    pub info: AdapterInfo,

    /// The device.
    pub device: Device,

    /// The device's queue.
    pub queue: GatedQueue,

    /// The cache the device's pipelines build through, where it keeps one.
    pub pipelines: Option<SavedPipelines>,
}
