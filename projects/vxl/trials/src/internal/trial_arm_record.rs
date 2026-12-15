use serde::{Deserialize, Serialize};

/// What `_runs/round.json` records of one arm.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrialArmRecord {
    /// The vxl binary the arm copied.
    pub vxl: String,

    /// The version the vxl binary prints.
    pub vxl_version: String,

    /// The SHA-256 of the arm's vxl binary.
    pub vxl_sha256: String,

    /// The skill the arm copied, or `printed` for the one the vxl binary
    /// prints.
    pub skill: String,

    /// The vxl versions the skill names, one a line.
    pub skill_vxl_version: String,

    /// The SHA-256 of the arm's skill folder.
    pub skill_sha256: String,

    /// The model of the arm's sessions.
    pub model: String,

    /// The effort of the arm's sessions.
    pub effort: String,
}
