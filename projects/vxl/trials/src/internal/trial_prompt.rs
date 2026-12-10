use serde::Deserialize;

/// One entry of `prompts.json`.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct TrialPrompt {
    /// The prompt's number, from 1.
    pub num: u32,

    /// The slot folder of the prompt's first run.
    pub dir: String,

    /// The prompt the session gets.
    pub prompt: String,

    /// What the prompt was chosen to stress.
    #[serde(default)]
    pub stress: Option<String>,

    /// An extra check the analysis runs.
    #[serde(default)]
    pub check: Option<String>,

    /// The close-ups the judge sees.
    #[serde(default)]
    pub shots: Vec<String>,
}

impl TrialPrompt {
    /// The run of slot `n`, 1 or 2.
    pub fn run(&self, n: u32) -> String {
        match n {
            1 => self.dir.clone(),

            _ => format!("{}-2", self.dir),
        }
    }
}
