use crate::{Result, TrialPrompt, trial_error};

/// The prompt whose slot folder is `dir`.
pub fn find_prompt<'a>(prompts: &'a [TrialPrompt], dir: &str) -> Result<&'a TrialPrompt> {
    prompts
        .iter()
        .find(|prompt| prompt.dir == dir)
        .ok_or_else(|| trial_error(format!("no prompt for {dir}")))
}
