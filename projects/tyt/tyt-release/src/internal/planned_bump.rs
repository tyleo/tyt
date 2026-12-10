use crate::BumpKind;

/// One crate's line in a release plan.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlannedBump {
    /// The crate's name.
    pub name: String,

    /// The crate's current version.
    pub old: String,

    /// The version the release gives it.
    pub new: String,

    /// How the version changes.
    pub kind: BumpKind,

    /// Why the crate bumps: `changed`, `named`, or `needs` with the crates it
    /// needs. Empty for a new crate.
    pub reason: String,
}

impl PlannedBump {
    /// The plan's printed cells for this crate.
    pub fn row(&self) -> Vec<String> {
        let mut row = vec![
            self.name.clone(),
            self.old.clone(),
            self.new.clone(),
            self.kind.to_string(),
        ];

        if !self.reason.is_empty() {
            row.push(self.reason.clone());
        }

        row
    }
}
