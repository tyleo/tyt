use crate::Result;
use clap::Parser;
use std::path::PathBuf;
use vxl_trials::{ArmOptions, SetupOptions, dependencies::Dependencies, setup_round};

/// Prepares a round: clears the slots, gives each its arm, and records the
/// round in `_runs/round.json`.
#[derive(Clone, Debug, Parser)]
#[command(
    name = "setup",
    after_help = "Slot 1 of each prompt runs arm 1, and its -2 slot runs arm 2. An arm's vxl \
                  defaults to the installed one and its skill to the one that vxl prints."
)]
pub struct TrialsSetup {
    /// The vxl binary of arm 1.
    #[arg(value_name = "binary", long = "vxl-1")]
    pub vxl_1: Option<PathBuf>,

    /// The skill of arm 1: a `SKILL.md` or a folder holding one.
    #[arg(value_name = "skill", long = "skill-1")]
    pub skill_1: Option<PathBuf>,

    /// The model of arm 1's sessions.
    #[arg(
        value_name = "model",
        long = "model-1",
        default_value = "claude-opus-5-5"
    )]
    pub model_1: String,

    /// The effort of arm 1's sessions.
    #[arg(value_name = "effort", long = "effort-1", default_value = "high")]
    pub effort_1: String,

    /// The vxl binary of arm 2.
    #[arg(value_name = "binary", long = "vxl-2")]
    pub vxl_2: Option<PathBuf>,

    /// The skill of arm 2: a `SKILL.md` or a folder holding one.
    #[arg(value_name = "skill", long = "skill-2")]
    pub skill_2: Option<PathBuf>,

    /// The model of arm 2's sessions.
    #[arg(
        value_name = "model",
        long = "model-2",
        default_value = "claude-opus-5-5"
    )]
    pub model_2: String,

    /// The effort of arm 2's sessions.
    #[arg(value_name = "effort", long = "effort-2", default_value = "high")]
    pub effort_2: String,
}

impl TrialsSetup {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        let options = SetupOptions {
            arms: [
                ArmOptions {
                    vxl: self.vxl_1,
                    skill: self.skill_1,
                    model: self.model_1,
                    effort: self.effort_1,
                },
                ArmOptions {
                    vxl: self.vxl_2,
                    skill: self.skill_2,
                    model: self.model_2,
                    effort: self.effort_2,
                },
            ],
        };

        Ok(setup_round(&dependencies, &options)?)
    }
}
