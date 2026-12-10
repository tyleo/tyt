use crate::BSdfStep;
use branded_id::U32Id;

/// The cells a `paint` or a `coat` keeps to.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum SdfStepOnto {
    /// Every live cell.
    All,

    /// The cells these `add` steps own.
    Steps(Vec<U32Id<BSdfStep>>),
}

impl SdfStepOnto {
    /// The `add` steps whose cells the step keeps to, or `None` for every live
    /// cell.
    pub fn step_ids(&self) -> Option<&[U32Id<BSdfStep>]> {
        match self {
            SdfStepOnto::All => None,
            SdfStepOnto::Steps(step_ids) => Some(step_ids),
        }
    }
}
