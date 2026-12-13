use crate::Result;
use std::{panic, sync::Arc, thread::JoinHandle};
use wgpu::Tlas;

/// A TLAS whose structures build on a thread of their own. A draw can bind
/// the TLAS before the build ends and can draw with it once
/// [`finish`](Self::finish) returns.
pub struct TlasBuild {
    tlas: Arc<Tlas>,

    /// The thread, until [`finish`](Self::finish) or a drop joins it.
    thread: Option<JoinHandle<Result<()>>>,
}

impl TlasBuild {
    /// The build of `tlas` that `thread` runs.
    pub fn new(tlas: Arc<Tlas>, thread: JoinHandle<Result<()>>) -> Self {
        TlasBuild {
            tlas,
            thread: Some(thread),
        }
    }

    /// The TLAS, for a bind group to hold.
    pub fn tlas(&self) -> &Tlas {
        &self.tlas
    }

    /// Waits for the thread, which ends once every build has gone to the
    /// queue. Errors as the thread does.
    pub fn finish(mut self) -> Result<()> {
        let thread = self.thread.take().expect("only a finish or a drop joins");

        thread
            .join()
            .unwrap_or_else(|panicked| panic::resume_unwind(panicked))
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
