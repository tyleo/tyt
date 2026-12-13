use std::{
    error::Error as StdError,
    fmt::{Display, Formatter, Result as FmtResult},
};

/// A bench config failure.
#[derive(Debug)]
pub enum Error {
    /// A `.voxbenchconfig` failed to load.
    Load { error: String },

    /// No profile is named `name`, which `asked_by` asks for as a base
    /// where it is set. `names` lists the profiles.
    NoProfile {
        name: String,
        asked_by: Option<String>,
        names: Vec<String>,
    },

    /// The profiles in `chain` build on each other in a cycle, the last on
    /// the first.
    ProfileCycle { chain: Vec<String> },

    /// The profile `profile` sets both `keys`, whose options exclude each
    /// other.
    ExclusiveValues { profile: String, keys: [String; 2] },
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            Error::Load { error } => write!(f, "a `.voxbenchconfig` failed to load: {error}"),

            Error::NoProfile {
                name,
                asked_by,
                names,
            } => {
                match asked_by {
                    Some(asked_by) => {
                        write!(f, "the profile `{asked_by}` builds on `{name}`, which ")?
                    }
                    None => write!(f, "the profile `{name}` ")?,
                }

                write!(f, "is not defined. The profiles are {}", names.join(", "))
            }

            Error::ProfileCycle { chain } => write!(
                f,
                "the profiles build on each other in a cycle: {}",
                chain.join(" on ")
            ),

            Error::ExclusiveValues {
                profile,
                keys: [a, b],
            } => write!(
                f,
                "the profile `{profile}` sets `{a}` and `{b}`, whose options exclude each other"
            ),
        }
    }
}

impl StdError for Error {}
