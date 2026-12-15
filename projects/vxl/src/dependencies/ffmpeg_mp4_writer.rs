use crate::Mp4Writer;
use std::{
    ffi::OsString,
    io::{Error as IOError, Result as IOResult, Write},
    num::NonZeroU32,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
};

/// An MP4 that an `ffmpeg` process encodes from the frames on its standard
/// input. Dropped before [`finish`](Mp4Writer::finish), it stops the process.
#[derive(Debug)]
pub struct FfmpegMp4Writer {
    path: PathBuf,

    child: Option<Child>,
}

impl FfmpegMp4Writer {
    /// Starts `ffmpeg` encoding the H.264 MP4 at `path`, `width` by `height`
    /// pixels at `fps` frames per second. ffmpeg's own errors go to this
    /// process's standard error.
    pub fn start(path: &Path, width: u32, height: u32, fps: NonZeroU32) -> IOResult<Self> {
        let mut args: Vec<OsString> = [
            "-loglevel",
            "error",
            "-nostats",
            "-y",
            "-f",
            "rawvideo",
            "-pixel_format",
            "rgb24",
            "-video_size",
            &format!("{width}x{height}"),
            "-framerate",
            &fps.to_string(),
            "-i",
            "-",
            "-vf",
            "scale=out_color_matrix=bt709:out_range=tv,format=yuv420p",
            "-colorspace",
            "bt709",
            "-color_primaries",
            "bt709",
            "-color_trc",
            "bt709",
            "-c:v",
            "libx264",
            "-crf",
            "18",
            "-movflags",
            "+faststart",
        ]
        .into_iter()
        .map(OsString::from)
        .collect();

        args.push(path.as_os_str().to_owned());

        let child = Command::new("ffmpeg")
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()?;

        Ok(Self {
            path: path.to_owned(),
            child: Some(child),
        })
    }
}

impl Mp4Writer for FfmpegMp4Writer {
    fn write_frame(&mut self, rgb: &[u8]) -> IOResult<()> {
        let stdin = self
            .child
            .as_mut()
            .and_then(|child| child.stdin.as_mut())
            .expect("a writer holds its process's input until it finishes");

        stdin.write_all(rgb).map_err(|error| {
            IOError::new(
                error.kind(),
                format!(
                    "ffmpeg stopped taking frames for {}: {error}",
                    self.path.display()
                ),
            )
        })
    }

    fn finish(mut self) -> IOResult<()> {
        let mut child = self
            .child
            .take()
            .expect("a writer holds its process until it finishes");

        // Closing the input ends the video.
        drop(child.stdin.take());

        let status = child.wait()?;

        if status.success() {
            return Ok(());
        }

        let ended = match status.code() {
            Some(code) => format!("exited with code {code}"),
            None => "ended on a signal".to_owned(),
        };

        Err(IOError::other(format!(
            "ffmpeg {ended} writing {}",
            self.path.display()
        )))
    }
}

impl Drop for FfmpegMp4Writer {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            // A writer dropped mid-video leaves no process behind. The kill
            // fails only when the process already ended.
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}
