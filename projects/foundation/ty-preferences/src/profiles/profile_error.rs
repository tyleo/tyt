use std::{
    error::Error as StdError,
    fmt::{Display, Formatter, Result as FmtResult},
};

/// Why a [`ProfileSet`](crate::ProfileSet) could not give a profile, or a
/// [`ProfileMerge`](crate::ProfileMerge) could not merge its profiles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProfileError {
    /// `asked_by` asks for the profile `name`, which no layer defines.
    /// `names` lists the defined profiles.
    Undefined {
        asked_by: String,
        name: String,
        names: Vec<String>,
    },

    /// The profiles of `chain` import each other in a cycle, each through the
    /// key of `keys` at its position. `chain` starts and ends at one profile.
    Cycle {
        chain: Vec<String>,
        keys: Vec<String>,
    },

    /// The profiles `names` both set `setting`, and neither imports the
    /// other.
    Overlap { setting: String, names: [String; 2] },
}

impl Display for ProfileError {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let quoted = |names: &[String]| -> Vec<String> {
            names.iter().map(|name| format!("`{name}`")).collect()
        };

        match self {
            ProfileError::Undefined {
                asked_by,
                name,
                names,
            } => {
                write!(
                    f,
                    "{asked_by} asks for the profile `{name}`, which is not defined. "
                )?;

                if names.is_empty() {
                    write!(f, "No profile is defined")
                } else {
                    write!(f, "The profiles are {}", quoted(names).join(", "))
                }
            }

            ProfileError::Cycle { chain, keys } => {
                write!(f, "the profiles import each other in a cycle: ")?;

                for (position, (key, (importer, imported))) in
                    (0..).zip(keys.iter().zip(chain.iter().zip(&chain[1..])))
                {
                    match position {
                        0 => write!(f, "`{importer}`'s {key} imports `{imported}`")?,
                        _ => write!(f, ", whose {key} imports `{imported}`")?,
                    }
                }

                Ok(())
            }

            ProfileError::Overlap {
                setting,
                names: [first, second],
            } => write!(
                f,
                "the profiles `{first}` and `{second}` both set {setting}, and neither imports \
                 the other"
            ),
        }
    }
}

impl StdError for ProfileError {}
