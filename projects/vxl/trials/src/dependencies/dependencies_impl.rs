use crate::dependencies::{Dependencies, FileStat, ProgramOutput, SessionCommand};
#[cfg(unix)]
use std::os::unix::{fs::PermissionsExt, process::ExitStatusExt};
use std::{
    env,
    ffi::OsString,
    fs::{self, File, OpenOptions},
    io::{self, ErrorKind, Read, Result as IOResult, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant, SystemTime},
};
use tempfile::{Builder, TempDir};

/// The trial dependencies over the real filesystem, processes, and clock.
#[derive(Clone, Copy, Debug, Default)]
pub struct DependenciesImpl;

impl Dependencies for DependenciesImpl {
    fn env_var(&self, name: &str) -> Option<OsString> {
        env::var_os(name)
    }

    fn current_dir(&self) -> IOResult<PathBuf> {
        env::current_dir()
    }

    fn current_exe(&self) -> IOResult<PathBuf> {
        env::current_exe()
    }

    fn args(&self) -> Vec<String> {
        env::args().collect()
    }

    fn read_stdin(&self) -> IOResult<Vec<u8>> {
        let mut bytes = Vec::new();
        io::stdin().read_to_end(&mut bytes)?;
        Ok(bytes)
    }

    fn now(&self) -> SystemTime {
        SystemTime::now()
    }

    fn sleep(&self, duration: Duration) {
        thread::sleep(duration);
    }

    fn read_file(&self, path: &Path) -> IOResult<Vec<u8>> {
        fs::read(path).map_err(|e| with_path(e, path))
    }

    fn write_file(&self, path: &Path, bytes: &[u8]) -> IOResult<()> {
        fs::write(path, bytes).map_err(|e| with_path(e, path))
    }

    fn append_file(&self, path: &Path, bytes: &[u8]) -> IOResult<()> {
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .and_then(|mut file| file.write_all(bytes))
            .map_err(|e| with_path(e, path))
    }

    fn touch(&self, path: &Path) -> IOResult<()> {
        OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .and_then(|file| file.set_modified(SystemTime::now()))
            .map_err(|e| with_path(e, path))
    }

    fn stat(&self, path: &Path) -> IOResult<Option<FileStat>> {
        let metadata = match fs::metadata(path) {
            Ok(metadata) => metadata,

            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),

            Err(e) => return Err(with_path(e, path)),
        };

        #[cfg(unix)]
        let is_executable = metadata.permissions().mode() & 0o111 != 0;
        #[cfg(not(unix))]
        let is_executable = metadata.is_file();

        Ok(Some(FileStat {
            is_dir: metadata.is_dir(),
            is_file: metadata.is_file(),
            is_executable,
            len: metadata.len(),
            modified: metadata.modified()?,
        }))
    }

    fn list_dir(&self, path: &Path) -> IOResult<Vec<String>> {
        let mut names = Vec::new();

        for entry in fs::read_dir(path).map_err(|e| with_path(e, path))? {
            names.push(entry?.file_name().to_string_lossy().into_owned());
        }

        Ok(names)
    }

    fn create_dir_all(&self, path: &Path) -> IOResult<()> {
        fs::create_dir_all(path).map_err(|e| with_path(e, path))
    }

    fn remove_all(&self, path: &Path) -> IOResult<()> {
        let result = match fs::symlink_metadata(path) {
            Ok(metadata) if metadata.is_dir() => fs::remove_dir_all(path),

            Ok(_) => fs::remove_file(path),

            Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),

            Err(e) => Err(e),
        };

        result.map_err(|e| with_path(e, path))
    }

    fn remove_dir(&self, path: &Path) -> IOResult<()> {
        fs::remove_dir(path).map_err(|e| with_path(e, path))
    }

    fn rename(&self, from: &Path, to: &Path) -> IOResult<()> {
        fs::rename(from, to).map_err(|e| with_path(e, from))
    }

    fn copy_file(&self, from: &Path, to: &Path) -> IOResult<()> {
        fs::copy(from, to)
            .map(|_| ())
            .map_err(|e| with_path(e, from))
    }

    fn copy_tree(&self, from: &Path, to: &Path) -> IOResult<()> {
        fs::create_dir_all(to).map_err(|e| with_path(e, to))?;

        for entry in fs::read_dir(from).map_err(|e| with_path(e, from))? {
            let entry = entry?;
            let target = to.join(entry.file_name());

            if entry.file_type()?.is_dir() {
                self.copy_tree(&entry.path(), &target)?;
            } else {
                self.copy_file(&entry.path(), &target)?;
            }
        }

        Ok(())
    }

    fn find_program(&self, name: &str) -> Option<PathBuf> {
        env::split_paths(&env::var_os("PATH")?)
            .map(|dir| dir.join(name))
            .find(|path| fs::metadata(path).is_ok_and(|metadata| is_executable_file(&metadata)))
    }

    fn run_capture(
        &self,
        program: &Path,
        args: &[OsString],
        dir: Option<&Path>,
    ) -> IOResult<ProgramOutput> {
        let mut command = Command::new(program);
        command.args(args);

        if let Some(dir) = dir {
            command.current_dir(dir);
        }

        let output = command.output().map_err(|e| with_path(e, program))?;

        Ok(ProgramOutput {
            code: output.status.code(),
            stdout: output.stdout,
            stderr: output.stderr,
        })
    }

    fn run_session(&self, session: &SessionCommand) -> IOResult<i32> {
        let mut path = OsString::from(&session.path_prefix);

        if let Some(rest) = env::var_os("PATH") {
            path.push(":");
            path.push(rest);
        }

        let mut command = Command::new(&session.program);
        command
            .args(&session.args)
            .current_dir(&session.dir)
            .env("PATH", path)
            .stdin(Stdio::from(File::open(&session.stdin)?))
            .stdout(Stdio::from(File::create(&session.stdout)?))
            .stderr(Stdio::from(File::create(&session.stderr)?));

        for name in &session.env_remove {
            command.env_remove(name);
        }

        let mut child = command.spawn()?;
        let deadline = Instant::now() + session.timeout;

        loop {
            if let Some(status) = child.try_wait()? {
                #[cfg(unix)]
                if let Some(signal) = status.signal() {
                    return Ok(128 + signal);
                }

                return Ok(status.code().unwrap_or(1));
            }

            if Instant::now() >= deadline {
                child.kill()?;
                child.wait()?;

                // `alarm` in the shell harness ended the session with SIGALRM.
                return Ok(142);
            }

            thread::sleep(Duration::from_secs(1));
        }
    }

    fn create_temp_dir(&self) -> IOResult<TempDir> {
        Builder::new().prefix("vxl-trials-").tempdir()
    }

    fn write_stdout(&self, bytes: &[u8]) -> IOResult<()> {
        let mut stdout = io::stdout().lock();
        stdout.write_all(bytes)?;
        stdout.flush()
    }

    fn write_stderr(&self, bytes: &[u8]) -> IOResult<()> {
        io::stderr().lock().write_all(bytes)
    }
}

/// Whether `metadata` describes a file anyone may execute.
fn is_executable_file(metadata: &fs::Metadata) -> bool {
    #[cfg(unix)]
    return metadata.is_file() && metadata.permissions().mode() & 0o111 != 0;

    #[cfg(not(unix))]
    return metadata.is_file();
}

/// `e` with `path` named in its message.
fn with_path(e: io::Error, path: &Path) -> io::Error {
    io::Error::new(e.kind(), format!("{}: {e}", path.display()))
}
