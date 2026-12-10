use std::path::PathBuf;

/// One arm of a round: the vxl binary, skill, model, and effort its sessions
/// run with.
#[derive(Clone, Debug, PartialEq)]
pub struct ArmOptions {
    /// The vxl binary, or `None` for the installed one.
    pub vxl: Option<PathBuf>,

    /// A `SKILL.md` or a folder holding one, or `None` for the skill the vxl
    /// binary prints.
    pub skill: Option<PathBuf>,

    /// The model of the arm's sessions.
    pub model: String,

    /// The effort of the arm's sessions.
    pub effort: String,
}
