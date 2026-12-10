use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use wgpu::{CommandBuffer, Queue, SubmissionIndex};

/// A device's queue behind a gate that each submit holds. Vulkan lets one
/// thread at a time use a queue. wgpu keeps its submits to that rule and
/// knows no other user of the queue. An OpenXR runtime uses the queue of
/// an app's device inside `xrBeginFrame`, `xrEndFrame`,
/// `xrAcquireSwapchainImage`, and `xrReleaseSwapchainImage`. A frame loop
/// that [holds](Self::hold) the gate around those calls keeps another
/// thread's submits out of them. Clones share the gate.
#[derive(Clone)]
pub struct GatedQueue {
    queue: Queue,

    gate: Arc<Mutex<()>>,
}

impl GatedQueue {
    /// Gates `queue`.
    pub fn new(queue: Queue) -> Self {
        GatedQueue {
            queue,
            gate: Arc::default(),
        }
    }

    /// Keeps every submit through the gate waiting until the guard drops.
    pub fn hold(&self) -> MutexGuard<'_, ()> {
        // The gate guards no value a holder's panic could leave broken.
        self.gate.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Submits as [`Queue::submit`] does while holding the gate.
    pub fn submit<I: IntoIterator<Item = CommandBuffer>>(
        &self,
        buffers: I,
    ) -> Option<SubmissionIndex> {
        let _held = self.hold();

        self.queue.submit(buffers)
    }

    /// The queue with no gate. A write needs none because it reaches the
    /// device with a later submit.
    pub fn ungated(&self) -> &Queue {
        &self.queue
    }
}
