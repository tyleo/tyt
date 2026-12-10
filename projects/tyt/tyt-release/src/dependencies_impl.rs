use crate::{Dependencies, Error, Result};
use std::{
    env, fs,
    io::{self, BufRead, BufReader, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::Duration,
};

/// Dependencies backed by real processes, the filesystem, and the network.
#[derive(Clone, Copy, Debug, Default)]
pub struct DependenciesImpl;

impl Dependencies for DependenciesImpl {
    fn current_dir(&self) -> Result<PathBuf> {
        Ok(env::current_dir()?)
    }

    fn output(&self, dir: &Path, program: &str, args: &[&str]) -> Result<Vec<u8>> {
        let output = Command::new(program).args(args).current_dir(dir).output()?;

        if !output.status.success() {
            return Err(Error::Release(format!(
                "`{program} {}` failed: {}",
                args.join(" "),
                String::from_utf8_lossy(&output.stderr).trim()
            )));
        }

        Ok(output.stdout)
    }

    fn succeeds(&self, dir: &Path, program: &str, args: &[&str]) -> Result<bool> {
        let status = Command::new(program)
            .args(args)
            .current_dir(dir)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()?;

        Ok(status.success())
    }

    fn run(&self, dir: &Path, program: &str, args: &[&str]) -> Result<()> {
        let status = Command::new(program).args(args).current_dir(dir).status()?;

        if !status.success() {
            return Err(Error::Release(format!(
                "`{program} {}` failed",
                args.join(" ")
            )));
        }

        Ok(())
    }

    fn run_keeping_stderr(
        &self,
        dir: &Path,
        program: &str,
        args: &[&str],
    ) -> Result<(bool, String)> {
        let mut child = Command::new(program)
            .args(args)
            .current_dir(dir)
            .stderr(Stdio::piped())
            .spawn()?;

        let stderr = child.stderr.take().expect("stderr is piped");
        let mut kept = String::new();

        for line in BufReader::new(stderr).lines() {
            let line = line?;
            writeln!(io::stderr(), "{line}")?;
            kept.push_str(&line);
            kept.push('\n');
        }

        Ok((child.wait()?.success(), kept))
    }

    fn http_get(&self, url: &str) -> Result<(u16, Vec<u8>)> {
        Ok(tyt_injection::http_get(url, &[])?)
    }

    fn read_to_string(&self, path: &Path) -> Result<String> {
        Ok(fs::read_to_string(path)?)
    }

    fn write(&self, path: &Path, contents: &str) -> Result<()> {
        Ok(fs::write(path, contents)?)
    }

    fn sleep(&self, duration: Duration) {
        thread::sleep(duration);
    }

    fn write_stdout(&self, contents: &[u8]) -> Result<()> {
        Ok(tyt_injection::write_stdout(contents)?)
    }
}
