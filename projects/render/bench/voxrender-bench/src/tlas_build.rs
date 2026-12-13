use crate::{GatedQueue, Result};
use std::{panic, thread::JoinHandle};
use wgpu::{
    AccelerationStructureInstanceFlags, Blas, CommandEncoderDescriptor, Device, Tlas, TlasInstance,
};

/// A TLAS whose BLASes build on a thread of their own. A draw can bind the
/// TLAS before the build ends and can draw with it once
/// [`finish`](Self::finish) returns.
pub struct TlasBuild {
    tlas: Tlas,

    /// Each instance's object, its rows from the object's grid cells to
    /// world, and its custom data.
    instances: Vec<(usize, [f32; 12], u32)>,

    /// The thread that gives each object's BLAS, until
    /// [`finish`](Self::finish) or a drop joins it.
    thread: Option<JoinHandle<Result<Vec<Option<Blas>>>>>,
}

impl TlasBuild {
    /// The build of `tlas` over `instances`, whose BLASes `thread` gives.
    pub fn new(
        tlas: Tlas,
        instances: Vec<(usize, [f32; 12], u32)>,
        thread: JoinHandle<Result<Vec<Option<Blas>>>>,
    ) -> Self {
        TlasBuild {
            tlas,
            instances,
            thread: Some(thread),
        }
    }

    /// The TLAS, for a bind group to hold.
    pub fn tlas(&self) -> &Tlas {
        &self.tlas
    }

    /// Waits for the thread, then submits the TLAS's build to `queue` with
    /// no wait. Errors as the thread does.
    pub fn finish(mut self, device: &Device, queue: &GatedQueue) -> Result<()> {
        let thread = self.thread.take().expect("only a finish or a drop joins");

        let blases = thread
            .join()
            .unwrap_or_else(|panicked| panic::resume_unwind(panicked))?;

        for (slot, &(object, rows, data)) in self.instances.iter().enumerate() {
            let blas = blases[object]
                .as_ref()
                .expect("an instance's object has quads");

            self.tlas[slot] = Some(TlasInstance::new(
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

        encoder.build_acceleration_structures([], [&self.tlas]);
        queue.submit([encoder.finish()]);

        Ok(())
    }
}

impl Drop for TlasBuild {
    /// Waits for a thread no [`finish`](Self::finish) joined. It ignores
    /// the thread's result because only a path that already errs drops the
    /// build before its finish.
    fn drop(&mut self) {
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
