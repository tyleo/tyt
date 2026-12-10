use crate::{Dependencies, Error, LineStream, Result};
#[cfg(unix)]
use std::os::unix::process::CommandExt;
use std::{
    fs,
    io::{self, BufRead, BufReader, Write},
    path::Path,
    process::{self, Child, Command, Stdio},
    result::Result as StdResult,
    sync::{
        OnceLock,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};

/// Whether Ctrl-C has asked the run to stop.
static INTERRUPTED: AtomicBool = AtomicBool::new(false);

/// Whether Ctrl-C's handler installed, or why not.
static HANDLER: OnceLock<StdResult<(), String>> = OnceLock::new();

/// The exit code of a process that a second Ctrl-C ends.
const INTERRUPT_EXIT: i32 = 130;

/// Dependencies backed by real processes, the filesystem, and stdout.
#[derive(Clone, Copy, Debug, Default)]
pub struct DependenciesImpl;

impl Dependencies for DependenciesImpl {
    fn output(&self, program: &str, args: &[&str]) -> Result<Vec<u8>> {
        let output = command(program, args).output()?;

        if !output.status.success() {
            return Err(Error::Command {
                command: format!("{program} {}", args.join(" ")),
                stderr: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
            });
        }

        Ok(output.stdout)
    }

    fn stream(&self, program: &str, args: &[&str]) -> Result<LineStream> {
        let mut child = command(program, args)
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;

        let stdout = child.stdout.take().expect("stdout is piped");
        let (sender, lines) = mpsc::channel();

        thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            let mut bytes = Vec::new();

            while reader
                .read_until(b'\n', &mut bytes)
                .is_ok_and(|read| read > 0)
            {
                // The device's log holds lines from every process, and some
                // hold bytes that are not UTF-8.
                let line = String::from_utf8_lossy(&bytes).trim_end().to_owned();

                if sender.send(line).is_err() {
                    break;
                }

                bytes.clear();
            }
        });

        Ok(LineStream::new(lines, Running(child)))
    }

    fn interrupted(&self) -> Result<bool> {
        let handler = HANDLER.get_or_init(|| {
            ctrlc::set_handler(|| {
                if INTERRUPTED.swap(true, Ordering::Relaxed) {
                    process::exit(INTERRUPT_EXIT);
                }
            })
            .map_err(|error| error.to_string())
        });

        handler.clone().map_err(Error::Handler)?;

        Ok(INTERRUPTED.load(Ordering::Relaxed))
    }

    fn sleep(&self, duration: Duration) {
        thread::sleep(duration);
    }

    fn create_dir_all(&self, path: &Path) -> Result<()> {
        Ok(fs::create_dir_all(path)?)
    }

    fn write(&self, path: &Path, contents: &[u8]) -> Result<()> {
        Ok(fs::write(path, contents)?)
    }

    fn write_stdout(&self, contents: &[u8]) -> Result<()> {
        let mut stdout = io::stdout().lock();

        stdout.write_all(contents)?;

        Ok(stdout.flush()?)
    }
}

/// A command for `program` with `args`. On Unix the command runs in a
/// process group of its own. The terminal's Ctrl-C then reaches only the
/// run, whose adb calls can still restore the headset.
fn command(program: &str, args: &[&str]) -> Command {
    let mut command = Command::new(program);

    command.args(args);

    #[cfg(unix)]
    command.process_group(0);

    command
}

/// A streaming program, which ends as it drops.
struct Running(Child);

impl Drop for Running {
    fn drop(&mut self) {
        // A program that has ended by itself fails the kill, which leaves
        // nothing to do.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
