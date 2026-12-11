use std::{
    error::Error as StdError,
    fmt::{Display, Formatter, Result as FmtResult},
    io::Error as IOError,
};

/// An error from this crate.
#[derive(Debug)]
pub enum Error {
    /// An I/O error.
    IO(IOError),

    /// No Meshy API key was configured.
    ApiKeyNotConfigured,

    /// An option was combined with `--model-type lowpoly`, which ignores it.
    /// Holds the conflicting flag's name.
    LowpolyConflict(&'static str),

    /// A texturing option was given without `--texture`. Holds the flag's name.
    TextureOptionWithoutTexture(&'static str),

    /// No texture style was given to `tyt meshy texture`.
    TextureStyleRequired,

    /// A source task file could not be read or parsed. Holds the reason.
    InvalidTaskFile(String),

    /// The texture prompt exceeded the 600-character maximum. Holds its length.
    TexturePromptTooLong(usize),

    /// A remesh option was given without `--remesh`. Holds the flag's name.
    RemeshOptionWithoutRemesh(&'static str),

    /// A Meshy 6-only option was given for a model that does not support it.
    /// Holds the option as written on the command line.
    Meshy6Only(&'static str),

    /// An input image used an extension Meshy does not accept. Holds the
    /// extension.
    UnsupportedImageFormat(String),

    /// The request could not be sent or its response could not be received.
    Http(String),

    /// Meshy returned an error response.
    Api(String),

    /// The Meshy response could not be interpreted.
    InvalidResponse(String),

    /// Polling timed out before the task completed. Holds the timeout, in
    /// seconds.
    PollTimeout(u64),
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Error::IO(e) => e.fmt(f),

            Error::ApiKeyNotConfigured => f.write_str(
                "no Meshy API key configured; add a \"meshy\" section with an \"apiKey\" \
                 to a .tytusrconfig file at your git root",
            ),

            Error::LowpolyConflict(flag) => {
                write!(f, "{flag} cannot be combined with --model-type lowpoly")
            }

            Error::TextureOptionWithoutTexture(flag) => write!(f, "{flag} requires --texture"),

            Error::TextureStyleRequired => f.write_str(
                "a texture style is required; pass one of --texture-prompt, \
                 --texture-prompt-file, or --texture-image",
            ),

            Error::InvalidTaskFile(reason) => write!(f, "invalid task file: {reason}"),

            Error::TexturePromptTooLong(len) => {
                write!(
                    f,
                    "the texture prompt is {len} characters, but the maximum is 600"
                )
            }

            Error::RemeshOptionWithoutRemesh(flag) => write!(f, "{flag} requires --remesh"),

            Error::Meshy6Only(flag) => write!(
                f,
                "{flag} is only supported when --model is meshy-6 or latest"
            ),

            Error::UnsupportedImageFormat(ext) => write!(
                f,
                "unsupported image format \"{ext}\"; Meshy accepts png, jpg, and jpeg"
            ),

            Error::Http(e) => write!(f, "Meshy request failed: {e}"),

            Error::Api(e) => write!(f, "Meshy API error: {e}"),

            Error::InvalidResponse(e) => write!(f, "unexpected Meshy response: {e}"),

            Error::PollTimeout(seconds) => write!(
                f,
                "timed out after {seconds}s waiting for the Meshy task to complete; its output \
                 was left \"pending\" and can be fetched later"
            ),
        }
    }
}

impl StdError for Error {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Error::IO(e) => Some(e),

            Error::ApiKeyNotConfigured
            | Error::LowpolyConflict(_)
            | Error::TextureOptionWithoutTexture(_)
            | Error::TextureStyleRequired
            | Error::InvalidTaskFile(_)
            | Error::TexturePromptTooLong(_)
            | Error::RemeshOptionWithoutRemesh(_)
            | Error::Meshy6Only(_)
            | Error::UnsupportedImageFormat(_)
            | Error::Http(_)
            | Error::Api(_)
            | Error::InvalidResponse(_)
            | Error::PollTimeout(_) => None,
        }
    }
}

impl From<IOError> for Error {
    fn from(e: IOError) -> Self {
        Error::IO(e)
    }
}
