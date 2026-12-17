use crate::{
    Result,
    cli::{StackedProfile, required},
    settings::EyesSettings,
};
use clap::{ArgAction, Args};
use voxrender_bench_config::{PartF64, PositiveF64};

/// How the Quest app draws the headset's eyes.
#[derive(Args, Clone, Debug)]
pub struct QuestEyes {
    /// Whether the app draws the runtime's foveated inset: each eye at half
    /// its pixels over its whole field of view, and an inset view over its
    /// middle at the whole pixels.
    #[arg(
        value_name = "insets",
        long,
        action = ArgAction::Set,
        num_args = 0..=1,
        default_missing_value = "true"
    )]
    pub insets: Option<bool>,

    /// The eyes' detail under the inset, in multiples of the inset's. Over
    /// 1 the eyes draw coarser copies than the inset.
    #[arg(value_name = "times", long)]
    pub eyes_detail: Option<PositiveF64>,

    /// The part of the eyes' recommended size the app draws along each
    /// side.
    #[arg(value_name = "part", long)]
    pub scale: Option<PartF64>,
}

impl QuestEyes {
    /// The eyes' settings. Errors on a value nothing sets.
    pub(crate) fn settings(&self, stacked: &StackedProfile) -> Result<EyesSettings> {
        let profile = &stacked.profile;

        Ok(EyesSettings {
            insets: required(self.insets, profile.insets, "--insets")?,
            eyes_detail: required(self.eyes_detail, profile.eyes_detail, "--eyes-detail")?.into(),
            scale: required(self.scale, profile.scale, "--scale")?.into(),
        })
    }
}
