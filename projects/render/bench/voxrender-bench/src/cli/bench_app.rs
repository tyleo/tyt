use std::fmt::{Display, Formatter, Result as FmtResult};

/// A bench app that takes profiles on its command line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BenchApp {
    Quest,

    Desktop,
}

impl BenchApp {
    /// The subcommands that take profiles, each with the profile its line
    /// starts from.
    pub fn defaults(self) -> &'static [(&'static str, &'static str)] {
        match self {
            BenchApp::Quest => &[("gallery", "quest-gallery"), ("scene", "quest-scene")],
            BenchApp::Desktop => &[("gallery", "desktop-gallery"), ("view", "scene")],
        }
    }

    /// The profile the subcommand `subcommand`'s line starts from, where
    /// it takes profiles.
    pub fn default_profile(self, subcommand: &str) -> Option<&'static str> {
        (self.defaults().iter())
            .find(|(name, _)| *name == subcommand)
            .map(|(_, profile)| *profile)
    }
}

impl Display for BenchApp {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            BenchApp::Quest => write!(f, "quest"),
            BenchApp::Desktop => write!(f, "desktop"),
        }
    }
}
