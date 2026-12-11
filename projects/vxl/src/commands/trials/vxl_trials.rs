use crate::Result;
use clap::Subcommand;
use std::path::PathBuf;
use vxl_trials::{
    ArmOptions, BlindViewsOptions, JudgeStatsOptions, archive_round, blind_views, build_gallery,
    build_viewer, dependencies::Dependencies, judge_stats, list_items, print_errors,
    print_transcript, process_metrics, run_trial, setup_round, snapshot, trust_slots, wait_trial,
};

/// Runs the voxel-modeling trials: headless Claude Code sessions that build
/// each prompt with the vxl-model skill, and the tools that judge them.
#[derive(Clone, Debug, Subcommand)]
#[command(subcommand_value_name = "command")]
pub enum VxlTrials {
    /// Moves the live round aside to `rounds/<round>`.
    #[command(
        name = "archive",
        after_help = "The archive takes each session's full transcript, any memory it wrote, and each arm's \
                      vxl binary and skill. Each slot keeps its .claude folder for the next round. A \
                      session's memory moves because the next session in the slot would load it."
    )]
    Archive {
        /// The name of the round under `rounds`.
        #[arg(value_name = "round")]
        round: String,
    },

    /// Renders a prompt's final models under neutral labels for a judge.
    #[command(
        name = "blind-views",
        after_help = "Each model a run reported renders under the review profile with the installed vxl as \
                      <label>-sheet-<n>.png, so every run shows the same views. The files land in the \
                      round's runs/<directory>/judge, and judge-order.json beside that folder maps each \
                      label to its source. For a prompt with shots, each label's SDF scripts, reports, and \
                      .voxj documents stay in judge/models/<label> for the shot agents. Prints the files by \
                      label."
    )]
    BlindViews {
        /// The prompt's directory.
        #[arg(value_name = "directory")]
        directory: String,

        /// One source per label A, B, and so on, comma-separated: 1 and 2 for
        /// the round's runs, r1 and r2 for the reference round's.
        #[arg(value_name = "order")]
        order: String,

        /// The archived round to judge in place of the live one.
        #[arg(value_name = "round", long)]
        round: Option<String>,

        /// The archived round whose runs `r1` and `r2` name.
        #[arg(value_name = "round", long)]
        reference: Option<String>,
    },

    /// Prints each failed tool call in a run's transcript.
    #[command(name = "errors")]
    Errors {
        /// The archived round to read in place of the live one.
        #[arg(value_name = "round", long)]
        round: Option<String>,

        /// The run.
        #[arg(value_name = "run")]
        run: String,
    },

    /// Builds a round's gallery page.
    #[command(
        name = "gallery",
        after_help = "The page lands in gallery/index.html under the trials folder for the live round, or in \
                      rounds/<round>/gallery/index.html for an archived one. A findings folder holds \
                      findings.json and the images it references. Each finding lists its evidence by the ids \
                      `trials items` prints, and every item has to sit in some finding."
    )]
    Gallery {
        /// The archived round to build in place of the live one.
        #[arg(value_name = "round", long)]
        round: Option<String>,

        /// The folder holding the round's ranked findings.
        #[arg(value_name = "dir", long)]
        findings: Option<PathBuf>,
    },

    /// Lists every item a round's analyses recorded.
    #[command(
        name = "items",
        after_help = "An id reads <prompt>.<run>.<field><index> for a run's item or <prompt>.<field><index> \
                      for a prompt's. The run fields are c flatColors, f failures, o operationsLacked, r \
                      reportDataLacked, s skillMisses, and w workarounds. The prompt fields are k comparison \
                      and x stressFindings."
    )]
    Items {
        /// The archived round to read in place of the live one.
        #[arg(value_name = "round", long)]
        round: Option<String>,

        /// The first and last prompt numbers to list. All of them by default.
        #[arg(value_name = "prompt", num_args = 2)]
        range: Vec<usize>,
    },

    /// Unblinds a round's judge rankings and compares two arms.
    #[command(
        name = "judge-stats",
        after_help = "Sources are comma-separated names such as \"run 1\" or \"reference 2\". Arm B defaults to \
                      the -2 slots, run 2 and reference 2, and arm A to the other sources. Each prompt \
                      scores the mean rank of arm A minus that of arm B over every judging, so a positive \
                      score favors arm B. The prompts' scores take a sign-flip permutation test and a \
                      bootstrap interval. Stability counts the source pairs whose order held across every \
                      judging of a prompt."
    )]
    JudgeStats {
        /// The archived round to read in place of the live one.
        #[arg(value_name = "round", long)]
        round: Option<String>,

        /// Arm A's sources.
        #[arg(value_name = "sources", long = "arm-a")]
        arm_a: Option<String>,

        /// Arm B's sources.
        #[arg(value_name = "sources", long = "arm-b")]
        arm_b: Option<String>,
    },

    /// Compares two arms on cost, time, and errors.
    #[command(
        name = "metrics",
        after_help = "Each spec puts one slot of a round, 1 or 2, in arm A or B. `live` names the live \
                      round. A round with its -2 slots on a second arm reads `r:1=A r:2=B`, and a slot- \
                      swapped pair adds `s:1=B s:2=A`. Each prompt scores the mean of arm B's runs minus arm \
                      A's for every metric. The scores take a sign-flip permutation test and a bootstrap \
                      interval."
    )]
    Metrics {
        /// The specs, each `<round>:<slot>=<arm>`.
        #[arg(value_name = "spec", required = true)]
        specs: Vec<String>,

        /// Prints every run's metrics first.
        #[arg(value_name = "runs", long)]
        runs: bool,
    },

    /// Runs one trial headless in its slot.
    #[command(
        name = "run",
        after_help = "The model and effort come from the run's arm in _runs/round.json. The run puts its \
                      arm's vxl first on PATH and stops after two hours."
    )]
    Run {
        /// The run: a prompt's directory, with `-2` for its second slot.
        #[arg(value_name = "run")]
        run: String,
    },

    /// Prepares a round.
    #[command(
        name = "setup",
        after_help = "Slot 1 of each prompt runs arm 1, and its -2 slot runs arm 2. An arm's vxl \
                      defaults to the installed one and its skill to the one that vxl prints."
    )]
    Setup {
        /// The vxl binary of arm 1.
        #[arg(value_name = "binary", long = "vxl-1")]
        vxl_1: Option<PathBuf>,

        /// The skill of arm 1: a `SKILL.md` or a folder holding one.
        #[arg(value_name = "skill", long = "skill-1")]
        skill_1: Option<PathBuf>,

        /// The model of arm 1's sessions.
        #[arg(
            value_name = "model",
            long = "model-1",
            default_value = "claude-opus-5-5"
        )]
        model_1: String,

        /// The effort of arm 1's sessions.
        #[arg(value_name = "effort", long = "effort-1", default_value = "high")]
        effort_1: String,

        /// The vxl binary of arm 2.
        #[arg(value_name = "binary", long = "vxl-2")]
        vxl_2: Option<PathBuf>,

        /// The skill of arm 2: a `SKILL.md` or a folder holding one.
        #[arg(value_name = "skill", long = "skill-2")]
        skill_2: Option<PathBuf>,

        /// The model of arm 2's sessions.
        #[arg(
            value_name = "model",
            long = "model-2",
            default_value = "claude-opus-5-5"
        )]
        model_2: String,

        /// The effort of arm 2's sessions.
        #[arg(value_name = "effort", long = "effort-2", default_value = "high")]
        effort_2: String,
    },

    /// The slots' hook that keeps each pass's renders.
    #[command(
        name = "snapshot",
        after_help = "PNGs with no voxj written since the last snapshot join that pass. The files a call \
                      writes decide, because a session can voxelize and render from a script. \
                      _runs/<run>/voxelizes lists the tool use of each call that wrote a voxj."
    )]
    Snapshot,

    /// Prints a run's transcript as plain text.
    #[command(
        name = "transcript",
        after_help = "For an archived round, it reads the run's copy of the transcript. For a live run, it \
                      reads the transcript in Claude Code's project folder for the run's slot."
    )]
    Transcript {
        /// The archived round to read in place of the live one.
        #[arg(value_name = "round", long)]
        round: Option<String>,

        /// The run.
        #[arg(value_name = "run")]
        run: String,

        /// The characters a long text keeps.
        #[arg(value_name = "limit", default_value_t = 4000)]
        limit: usize,
    },

    /// Marks every slot trusted in `~/.claude.json`.
    #[command(
        name = "trust",
        after_help = "A headless session ignores the settings of an untrusted directory. A person runs this, \
                      never an agent, because it edits ~/.claude.json."
    )]
    Trust,

    /// Builds a page for ranking a judged round by eye.
    #[command(
        name = "viewer",
        after_help = "Each prompt's judge folder, which `trials blind-views` and the shot agents fill, \
                      becomes one image strip per label holding the sheet's five views and the shots. A view \
                      a model lacks shows as a blank tile. The page lands in viewer/ under the trials folder \
                      for the live round, or under rounds/<round> for an archived one. It saves the places \
                      to its artifact's db."
    )]
    Viewer {
        /// The archived round to build in place of the live one.
        #[arg(value_name = "round", long)]
        round: Option<String>,
    },

    /// Waits up to nine minutes for a run to finish.
    #[command(
        name = "wait",
        after_help = "Prints \"done <exit code>\" or \"running <minutes> min, <passes> passes\"."
    )]
    Wait {
        /// The run to wait for.
        #[arg(value_name = "run")]
        run: String,
    },
}

impl VxlTrials {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        let deps = &dependencies;
        let result = match self {
            VxlTrials::Archive { round } => archive_round(deps, &round),

            VxlTrials::BlindViews {
                directory,
                order,
                round,
                reference,
            } => blind_views(
                deps,
                &BlindViewsOptions {
                    directory,
                    order,
                    round,
                    reference,
                },
            ),

            VxlTrials::Errors { round, run } => print_errors(deps, round.as_deref(), &run),

            VxlTrials::Gallery { round, findings } => {
                build_gallery(deps, round.as_deref(), findings.as_deref())
            }

            VxlTrials::Items { round, range } => {
                let range = match range.as_slice() {
                    [first, last] => Some((*first, *last)),

                    _ => None,
                };

                list_items(deps, round.as_deref(), range)
            }

            VxlTrials::JudgeStats {
                round,
                arm_a,
                arm_b,
            } => judge_stats(
                deps,
                &JudgeStatsOptions {
                    round,
                    arm_a,
                    arm_b,
                },
            ),

            VxlTrials::Metrics { specs, runs } => process_metrics(deps, &specs, runs),

            VxlTrials::Run { run } => run_trial(deps, &run),

            VxlTrials::Setup {
                vxl_1,
                skill_1,
                model_1,
                effort_1,
                vxl_2,
                skill_2,
                model_2,
                effort_2,
            } => setup_round(
                deps,
                &[
                    ArmOptions {
                        vxl: vxl_1,
                        skill: skill_1,
                        model: model_1,
                        effort: effort_1,
                    },
                    ArmOptions {
                        vxl: vxl_2,
                        skill: skill_2,
                        model: model_2,
                        effort: effort_2,
                    },
                ],
            ),

            VxlTrials::Snapshot => snapshot(deps),

            VxlTrials::Transcript { round, run, limit } => {
                print_transcript(deps, round.as_deref(), &run, limit)
            }

            VxlTrials::Trust => trust_slots(deps),

            VxlTrials::Viewer { round } => build_viewer(deps, round.as_deref()),

            VxlTrials::Wait { run } => wait_trial(deps, &run),
        };

        Ok(result?)
    }
}
