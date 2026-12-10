use crate::{
    Result,
    commands::{
        TrialsArchive, TrialsBlindViews, TrialsErrors, TrialsGallery, TrialsItems,
        TrialsJudgeStats, TrialsMetrics, TrialsRun, TrialsSetup, TrialsSnapshot, TrialsTranscript,
        TrialsTrust, TrialsViewer, TrialsWait,
    },
};
use clap::Subcommand;
use vxl_trials::dependencies::Dependencies;

/// Runs the voxel-modeling trials: headless Claude Code sessions that build
/// each prompt with the vxl-model skill, and the tools that judge them.
#[derive(Clone, Debug, Subcommand)]
#[command(subcommand_value_name = "command")]
pub enum VxlTrials {
    /// Moves the live round aside to `rounds/<round>`.
    #[command(name = "archive")]
    Archive(TrialsArchive),

    /// Renders a prompt's final models under neutral labels for a judge.
    #[command(name = "blind-views")]
    BlindViews(TrialsBlindViews),

    /// Prints each failed tool call in a run's transcript.
    #[command(name = "errors")]
    Errors(TrialsErrors),

    /// Builds a round's gallery page.
    #[command(name = "gallery")]
    Gallery(TrialsGallery),

    /// Lists every item a round's analyses recorded.
    #[command(name = "items")]
    Items(TrialsItems),

    /// Unblinds a round's judge rankings and compares two arms.
    #[command(name = "judge-stats")]
    JudgeStats(TrialsJudgeStats),

    /// Compares two arms on cost, time, and errors.
    #[command(name = "metrics")]
    Metrics(TrialsMetrics),

    /// Runs one trial headless in its slot.
    #[command(name = "run")]
    Run(TrialsRun),

    /// Prepares a round.
    #[command(name = "setup")]
    Setup(TrialsSetup),

    /// The slots' hook that keeps each pass's renders.
    #[command(name = "snapshot")]
    Snapshot(TrialsSnapshot),

    /// Prints a run's transcript as plain text.
    #[command(name = "transcript")]
    Transcript(TrialsTranscript),

    /// Marks every slot trusted in `~/.claude.json`.
    #[command(name = "trust")]
    Trust(TrialsTrust),

    /// Builds a page for ranking a judged round by eye.
    #[command(name = "viewer")]
    Viewer(TrialsViewer),

    /// Waits up to nine minutes for a run to finish.
    #[command(name = "wait")]
    Wait(TrialsWait),
}

impl VxlTrials {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        match self {
            VxlTrials::Archive(command) => command.execute(dependencies),
            VxlTrials::BlindViews(command) => command.execute(dependencies),
            VxlTrials::Errors(command) => command.execute(dependencies),
            VxlTrials::Gallery(command) => command.execute(dependencies),
            VxlTrials::Items(command) => command.execute(dependencies),
            VxlTrials::JudgeStats(command) => command.execute(dependencies),
            VxlTrials::Metrics(command) => command.execute(dependencies),
            VxlTrials::Run(command) => command.execute(dependencies),
            VxlTrials::Setup(command) => command.execute(dependencies),
            VxlTrials::Snapshot(command) => command.execute(dependencies),
            VxlTrials::Transcript(command) => command.execute(dependencies),
            VxlTrials::Trust(command) => command.execute(dependencies),
            VxlTrials::Viewer(command) => command.execute(dependencies),
            VxlTrials::Wait(command) => command.execute(dependencies),
        }
    }
}
