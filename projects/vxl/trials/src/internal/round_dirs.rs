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
