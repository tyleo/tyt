use crate::{BTilePlacement, GatedQueue, Result};
use branded_id::UsizeId;
use std::{panic, thread::JoinHandle};
use wgpu::{
    AccelerationStructureInstanceFlags, Blas, CommandEncoderDescriptor, Device, Tlas, TlasInstance,
};

/// A TLAS whose BLASes build on a thread of their own. A draw can bind the
/// TLAS before the build ends and can draw with it once
/// [`finish`](Self::finish) returns.
pub struct TlasBuild {
    tlas: Tlas,

    /// Each instance's placement, its object, its rows from the object's
    /// grid cells to world, and its custom data, in the placements' order.
    instances: Vec<(UsizeId<BTilePlacement>, usize, [f32; 12], u32)>,

    thread: BlasThread,
}

/// The thread that gives each object's BLAS, until
/// [`TlasBuild::finish`] or a drop joins it.
struct BlasThread(Option<JoinHandle<Result<Vec<Option<Blas>>>>>);

impl TlasBuild {
    /// The build of `tlas` over `instances`, whose BLASes `thread` gives.
    pub fn new(
        tlas: Tlas,
        instances: Vec<(UsizeId<BTilePlacement>, usize, [f32; 12], u32)>,
        thread: JoinHandle<Result<Vec<Option<Blas>>>>,
    ) -> Self {
        TlasBuild {
            tlas,
            instances,
            thread: BlasThread(Some(thread)),
        }
    }

    /// The TLAS, for a bind group to hold.
    pub fn tlas(&self) -> &Tlas {
        &self.tlas
    }

    /// The slot of `placement`'s instance. `None` when its object has no
    /// quads.
    pub fn slot(&self, placement: UsizeId<BTilePlacement>) -> Option<usize> {
        (self.instances)
            .binary_search_by_key(&placement, |&(placement, ..)| placement)
            .ok()
    }

    /// Waits for the thread, then submits the TLAS's build to `queue` with
    /// no wait. Returns the TLAS. Errors as the thread does.
    pub fn finish(self, device: &Device, queue: &GatedQueue) -> Result<Tlas> {
        let TlasBuild {
            mut tlas,
            instances,
            mut thread,
        } = self;

        let blases = (thread.0.take())
            .expect("only a finish or a drop joins")
            .join()
            .unwrap_or_else(|panicked| panic::resume_unwind(panicked))?;

        for (slot, &(_, object, rows, data)) in instances.iter().enumerate() {
            let blas = blases[object]
                .as_ref()
                .expect("an instance's object has quads");

            tlas[slot] = Some(TlasInstance::new(
                blas,
                rows,
                data,
                0xff,
                0,
                AccelerationStructureInstanceFlags::empty(),
            ));
        }

        let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor {
            label: Some("quad structures"),
        });

        encoder.build_acceleration_structures([], [&tlas]);
        queue.submit([encoder.finish()]);

        Ok(tlas)
    }
}

impl Drop for BlasThread {
    /// Waits for a thread no [`TlasBuild::finish`] joined. It ignores the
    /// thread's result because only a path that already errs drops the
    /// build before its finish.
    fn drop(&mut self) {
        if let Some(thread) = self.0.take() {
            let _ = thread.join();
        }
    }
}
