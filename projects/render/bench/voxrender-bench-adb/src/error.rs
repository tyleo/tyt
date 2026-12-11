use std::{
    error::Error as StdError,
    fmt::{Display, Formatter, Result as FmtResult},
    io::Error as IOError,
    path::PathBuf,
    string::FromUtf8Error,
};

/// An error from a run of the Quest app.
#[derive(Debug)]
pub enum Error {
    /// An I/O operation failed.
    IO(IOError),

    /// A program's output is not UTF-8.
    Utf8(FromUtf8Error),

    /// `command` failed, and wrote `stderr`.
    Command { command: String, stderr: String },

    /// The headset script's `mode` failed, and wrote `stderr`.
    Script { mode: String, stderr: String },

    /// The headset's power manager reported no state.
    NoPowerState,

    /// The headset is in `state`, not in standby. Someone may be wearing it.
    Worn { state: String },

    /// Another run holds the headset, or the watchdog of a run that stopped
    /// is restoring it, which takes up to `seconds`.
    Held { seconds: u64 },

    /// The headset's watchdog did not start.
    Watchdog,

    /// The age of the headset's lease reads as `text`, which is no count of
    /// seconds.
    Age { text: String },

    /// `text` cannot set one of the app's properties.
    Property { text: String },

    /// `text` holds a single quote, which the headset's shell cannot take
    /// between single quotes.
    Quote { text: String },

    /// The path `path` is not UTF-8, which adb takes.
    Path { path: PathBuf },

    /// The app's memory reads as `text`, which holds no byte counts.
    Memory { text: String },

    /// The app ended the run, as its log's `line` says.
    App { line: String },

    /// The first model did not land within `seconds`.
    Landing { seconds: u64 },

    /// The app logged no `pin` line soon after the property took `pin`.
    Pin { pin: String },

    /// A pin cannot hold for `seconds`, which is not over the seconds its
    /// frames take to settle.
    Seconds { seconds: f64 },

    /// A streamed program ended, as `adb logcat` does when the headset
    /// disconnects.
    StreamEnded,

    /// Ctrl-C stopped the run.
    Interrupted,

    /// Ctrl-C's handler would not install.
    Handler(String),
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Error::IO(error) => error.fmt(f),
            Error::Utf8(error) => error.fmt(f),
            Error::Command { command, stderr } => write!(f, "`{command}` failed: {stderr}"),
            Error::Script { mode, stderr } => {
                write!(f, "the headset script's {mode} failed: {stderr}")
            }
            Error::NoPowerState => write!(f, "the headset's power manager reported no state"),
            Error::Worn { state } => write!(
                f,
                "the headset is in {state}, not in standby; take it off and wait for standby"
            ),
            Error::Held { seconds } => write!(
                f,
                "another run holds the headset, or the watchdog of a run that stopped is \
                 restoring it, which takes up to {seconds} s"
            ),
            Error::Watchdog => write!(f, "the headset's watchdog did not start"),
            Error::Age { text } => write!(f, "the age of the headset's lease reads as {text:?}"),
            Error::Property { text } => write!(
                f,
                "{text:?} is not name=value with a name of lowercase letters, digits, and \
                 underscores"
            ),
            Error::Quote { text } => {
                write!(
                    f,
                    "{text:?} holds a single quote, which the headset's shell cannot take"
                )
            }
            Error::Path { path } => write!(f, "{} is not UTF-8", path.display()),
            Error::Memory { text } => write!(f, "the app's memory reads as {text:?}"),
            Error::App { line } => write!(f, "the app ended the run: {line}"),
            Error::Landing { seconds } => {
                write!(f, "the first model did not land within {seconds} s")
            }
            Error::Pin { pin } => write!(f, "the app logged no pin line for {pin:?}"),
            Error::Seconds { seconds } => write!(
                f,
                "a pin cannot hold for {seconds} s, which is not over the seconds its frames \
                 take to settle"
            ),
            Error::StreamEnded => write!(f, "the log ended, as when the headset disconnects"),
            Error::Interrupted => write!(f, "Ctrl-C stopped the run"),
            Error::Handler(error) => write!(f, "Ctrl-C's handler would not install: {error}"),
        }
    }
}

impl StdError for Error {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Error::IO(error) => Some(error),
            Error::Utf8(error) => Some(error),
            _ => None,
        }
    }
}

impl From<IOError> for Error {
    fn from(error: IOError) -> Self {
        Error::IO(error)
    }
}

impl From<FromUtf8Error> for Error {
    fn from(error: FromUtf8Error) -> Self {
        Error::Utf8(error)
    }
}
