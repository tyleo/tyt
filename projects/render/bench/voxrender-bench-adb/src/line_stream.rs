use crate::{Error, Result};
use std::{
    sync::mpsc::{Receiver, RecvTimeoutError},
    time::Duration,
};

/// A running program's lines of output as they come. Dropping the stream
/// drops its source, which ends the program.
pub struct LineStream {
    lines: Receiver<String>,

    _source: Box<dyn Send>,
}

impl LineStream {
    /// A stream of the lines `lines` receives, which keeps `source` until
    /// it drops.
    pub fn new(lines: Receiver<String>, source: impl Send + 'static) -> Self {
        LineStream {
            lines,
            _source: Box::new(source),
        }
    }

    /// The next line, or `None` when none comes within `wait`. Errors once
    /// the program has ended and its lines have run out.
    pub fn next(&self, wait: Duration) -> Result<Option<String>> {
        match self.lines.recv_timeout(wait) {
            Ok(line) => Ok(Some(line)),
            Err(RecvTimeoutError::Timeout) => Ok(None),
            Err(RecvTimeoutError::Disconnected) => Err(Error::StreamEnded),
        }
    }
}
