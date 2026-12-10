use crate::{Result, dependencies::Dependencies, trial_error, trials_root};
use std::path::PathBuf;

/// The folders of the live round, or of an archived one under `rounds`.
#[derive(Clone, Debug, PartialEq)]
pub struct RoundDirs {
    /// The trials folder.
    pub root: PathBuf,

    /// The archived round, or `None` for the live one.
    pub round: Option<String>,
}

impl RoundDirs {
    /// The folders of `round`, or of the live round for `None`, under the
    /// trials folder. Errors when `round` names no archived round.
    pub fn open(dependencies: &impl Dependencies, round: Option<&str>) -> Result<Self> {
        let dirs = RoundDirs {
            root: trials_root(dependencies)?,
            round: round.map(String::from),
        };

        if let Some(round) = round
            && !dependencies
                .stat(&dirs.base())?
                .is_some_and(|stat| stat.is_dir)
        {
            return Err(trial_error(format!(
                "no round {round} in {}",
                dirs.root.join("rounds").display()
            )));
        }

        Ok(dirs)
    }

    /// The round's own folder: the trials folder for the live round.
    pub fn base(&self) -> PathBuf {
        match &self.round {
            Some(round) => self.root.join("rounds").join(round),

            None => self.root.clone(),
        }
    }

    /// The folder holding the round's run records.
    pub fn runs_dir(&self) -> PathBuf {
        match &self.round {
            Some(round) => self.root.join("rounds").join(round).join("runs"),

            None => self.root.join("_runs"),
        }
    }

    /// The folder the run `run` worked in.
    pub fn slot_dir(&self, run: &str) -> PathBuf {
        match &self.round {
            Some(round) => self.root.join("rounds").join(round).join("slots").join(run),

            None => self.root.join(run),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::RoundDirs;
    use std::path::PathBuf;

    #[test]
    fn the_live_round_sits_in_the_trials_folder() {
        let dirs = RoundDirs {
            root: PathBuf::from("/t"),
            round: None,
        };

        assert_eq!(dirs.base(), PathBuf::from("/t"));
        assert_eq!(dirs.runs_dir(), PathBuf::from("/t/_runs"));
        assert_eq!(dirs.slot_dir("chair-2"), PathBuf::from("/t/chair-2"));
    }

    #[test]
    fn an_archived_round_sits_under_rounds() {
        let dirs = RoundDirs {
            root: PathBuf::from("/t"),
            round: Some("r1".into()),
        };

        assert_eq!(dirs.base(), PathBuf::from("/t/rounds/r1"));
        assert_eq!(dirs.runs_dir(), PathBuf::from("/t/rounds/r1/runs"));
        assert_eq!(
            dirs.slot_dir("chair"),
            PathBuf::from("/t/rounds/r1/slots/chair")
        );
    }
}
