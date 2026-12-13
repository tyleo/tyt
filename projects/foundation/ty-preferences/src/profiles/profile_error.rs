use std::{
    error::Error as StdError,
    fmt::{Display, Formatter, Result as FmtResult},
};

/// Why a [`ProfileSet`](crate::ProfileSet) could not give a profile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProfileError {
    /// `asked_by` asks for the profile `name`, which no layer defines.
    /// `names` lists the defined profiles.
    Undefined {
        asked_by: String,
        name: String,
        names: Vec<String>,
    },

    /// The profiles of `chain` import each other in a cycle through their
    /// `key` lists. `chain` starts and ends at `name`.
    Cycle {
        name: String,
        key: String,
        chain: Vec<String>,
    },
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

            ProfileError::Cycle { name, key, chain } => write!(
                f,
                "the profile `{name}`'s {key} cycles: {}",
                quoted(chain).join(" imports ")
            ),
        }
    }
}

impl StdError for ProfileError {}
