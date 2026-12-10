use crate::{AppMemory, Dependencies, Error, LineStream, LogLine, Result, StartOutcome, TAG};
use std::{
    collections::BTreeMap,
    time::{Duration, Instant},
};

/// The time between two reads of the app's memory.
const POLL: Duration = Duration::from_millis(500);

/// The device's log from a start of the app on, read a line at a time. The
/// log notes the app's process, the error lines the process writes, and
/// the app's memory twice a second.
pub struct AppLog<'a, D: Dependencies> {
    dependencies: &'a D,

    stream: LineStream,

    /// The app's process, from the app's first line.
    pid: Option<u32>,

    /// The device's time at the latest entry.
    latest: f64,

    /// The lines so far, while the log keeps them.
    kept: Option<Vec<String>>,

    /// The count of the error lines the app's process wrote, by tag.
    errors: BTreeMap<String, u32>,

    /// The app's memory at the latest read.
    memory: Option<AppMemory>,

    /// The most of each value of the app's memory.
    most: Option<AppMemory>,

    /// When the next read of the app's memory comes.
    poll: Instant,
}

impl<'a, D: Dependencies> AppLog<'a, D> {
    /// The log `stream` holds, which keeps each line while `keep` holds.
    pub fn new(dependencies: &'a D, stream: LineStream, keep: bool) -> Self {
        AppLog {
            dependencies,
            stream,
            pid: None,
            latest: 0.0,
            kept: keep.then(Vec::new),
            errors: BTreeMap::new(),
            memory: None,
            most: None,
            poll: Instant::now(),
        }
    }

    /// The next entry, or `None` once `deadline` passes. Errors once Ctrl-C
    /// stops the run or the log ends.
    pub fn next(&mut self, deadline: Instant) -> Result<Option<LogLine>> {
        loop {
            if self.dependencies.interrupted()? {
                return Err(Error::Interrupted);
            }

            let now = Instant::now();

            if now >= self.poll {
                self.read_memory()?;
                self.poll = now + POLL;
            }

            if now >= deadline {
                return Ok(None);
            }

            let Some(text) = self.stream.next((deadline - now).min(self.poll - now))? else {
                continue;
            };

            let line = LogLine::parse(&text);

            if let Some(kept) = &mut self.kept {
                kept.push(text);
            }

            let Some(line) = line else {
                continue;
            };

            if self.pid.is_none() && line.tag == TAG {
                self.pid = Some(line.pid);
            }

            if self.pid == Some(line.pid) && matches!(line.level, 'E' | 'F') {
                *self.errors.entry(line.tag.clone()).or_default() += 1;
            }

            self.latest = line.time;

            return Ok(Some(line));
        }
    }

    /// Reads until the app's first model lands or fails, the app dies, or
    /// `deadline` passes.
    pub fn outcome(&mut self, deadline: Instant) -> Result<StartOutcome> {
        while let Some(line) = self.next(deadline)? {
            if let Some(outcome) = StartOutcome::of(&line, self.pid) {
                return Ok(outcome);
            }
        }

        Ok(StartOutcome::TimedOut)
    }

    /// The app's process, once the app has written a line.
    pub fn pid(&self) -> Option<u32> {
        self.pid
    }

    /// The device's time at the latest entry.
    pub fn latest(&self) -> f64 {
        self.latest
    }

    /// The count of the error lines the app's process wrote, by tag.
    pub fn errors(&self) -> &BTreeMap<String, u32> {
        &self.errors
    }

    /// The app's memory at the latest read.
    pub fn memory(&self) -> Option<AppMemory> {
        self.memory
    }

    /// The most of each value of the app's memory.
    pub fn most(&self) -> Option<AppMemory> {
        self.most
    }

    /// The lines the log kept, while it keeps them.
    pub fn into_kept(self) -> Option<Vec<String>> {
        self.kept
    }

    /// Reads the app's memory once the app's process is known.
    fn read_memory(&mut self) -> Result<()> {
        let Some(pid) = self.pid else {
            return Ok(());
        };

        if let Some(memory) = AppMemory::read(self.dependencies, pid)? {
            self.memory = Some(memory);
            self.most = Some(self.most.map_or(memory, |most| most.most(memory)));
        }

        Ok(())
    }
}
