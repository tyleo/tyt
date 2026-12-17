use crate::{
    Error, Result,
    cli::{LampArgs, QuestBudget, StackedProfile, required},
    settings::{BudgetKnob, DrawSettings},
};
use clap::{ArgAction, Args};
use voxrender_bench_config::{BenchLampShading, NonNegativeF64, PartF64};
use voxrender_wgpu::LampShading;

/// How each app's views draw.
#[derive(Args, Clone, Debug)]
pub struct DrawArgs {
    /// The fewest pixels a voxel spans before a coarser copy of its object
    /// draws in its place. At 0, every voxel draws and no object keeps a
    /// coarser copy.
    #[arg(value_name = "pixels", long)]
    pub detail: Option<NonNegativeF64>,

    /// Whether each view keeps a history, which mixes each frame's pixels
    /// with what the frames before showed of the same points and stills
    /// the shimmer of far voxels.
    #[arg(
        value_name = "history",
        long,
        action = ArgAction::Set,
        num_args = 0..=1,
        default_missing_value = "true"
    )]
    pub history: Option<bool>,

    /// The part of the target's width and height each frame draws at
    /// under a history, over 0 and at most 1. The history fills the rest of
    /// the pixels, which costs a moving view some of its sharpness.
    #[arg(value_name = "part", long)]
    pub history_scale: Option<PartF64>,

    /// The degrees each eye's field of view can turn before the view's
    /// boxes need a new sort. A sort leaves out the boxes no eye sees
    /// within that turn, and 180 leaves out none.
    #[arg(value_name = "degrees", long)]
    pub turn_slack: Option<NonNegativeF64>,

    /// The most point and spot lights shaded per pixel that reach one tile
    /// of 16 by 16 by 16 voxels. Each one a tile takes costs its pixels a
    /// light's shading. A scene that puts more on a tile fails to load.
    #[arg(value_name = "count", long)]
    pub tile_lights: Option<usize>,

    #[command(flatten)]
    pub lamps: LampArgs,
}

impl DrawArgs {
    /// The settings of a command whose detail and part hold still. A profile's
    /// budget errors.
    pub(crate) fn held_settings(&self, stacked: &StackedProfile) -> Result<DrawSettings<f64>> {
        let held = |knob, key| match knob {
            BudgetKnob::Held(value) => Ok(value),

            BudgetKnob::Moved(_) => {
                Err(stacked.misfit(key, "to a budget, which only the Quest gallery takes"))
            }
        };

        self.settings(stacked, None, held)
    }

    /// The settings of the Quest gallery, whose `budget` can take the detail
    /// and the part.
    pub(crate) fn budget_settings(
        &self,
        budget: &QuestBudget,
        stacked: &StackedProfile,
    ) -> Result<DrawSettings<BudgetKnob>> {
        self.settings(stacked, Some(budget), |knob, _| Ok(knob))
    }

    /// The settings the flags, `budget`, and `stacked` give. Errors on a value
    /// nothing sets.
    fn settings<K>(
        &self,
        stacked: &StackedProfile,
        budget: Option<&QuestBudget>,
        knob: impl Fn(BudgetKnob, &'static str) -> Result<K>,
    ) -> Result<DrawSettings<K>> {
        let profile = &stacked.profile;

        let unset = |held, moved| Error::Unset {
            options: match budget {
                Some(_) => vec![held, moved],
                None => vec![held],
            },
        };

        let detail = (self.detail.map(|pixels| BudgetKnob::Held(pixels.into())))
            .or_else(|| budget.and_then(|budget| moved(&budget.detail_budget)))
            .or(profile.detail.map(BudgetKnob::from))
            .ok_or_else(|| unset("--detail", "--detail-budget"))?;

        let detail = knob(detail, "detail")?;

        let history = if required(self.history, profile.history, "--history")? {
            let part = (self.history_scale.map(|part| BudgetKnob::Held(part.into())))
                .or_else(|| budget.and_then(|budget| moved(&budget.history_budget)))
                .or(profile.history_scale.map(BudgetKnob::from))
                .ok_or_else(|| unset("--history-scale", "--history-budget"))?;

            Some(knob(part, "historyScale")?)
        } else {
            None
        };

        let lamp_shadings = match self.lamps.shadings()? {
            Some(shadings) => shadings,

            None => (profile.light_shading.iter().flatten())
                .map(|(&light, &shading)| (light, lamp_shading(shading)))
                .collect(),
        };

        Ok(DrawSettings {
            detail,
            history,
            turn_slack: required(self.turn_slack, profile.turn_slack, "--turn-slack")?.into(),
            tile_lights: required(self.tile_lights, profile.tile_lights, "--tile-lights")?,
            lamp_shading: required(
                self.lamps.lamp_shading,
                profile.lamp_shading.map(lamp_shading),
                "--lamp-shading",
            )?,
            lamp_shadings,
        })
    }
}

/// The knob a budget flag's `rungs` give, where the line sets them.
fn moved<T: Copy + Into<f64>>(rungs: &Option<Vec<T>>) -> Option<BudgetKnob> {
    let rungs: [T; 3] = (rungs.as_deref()?)
        .try_into()
        .expect("clap's num_args guarantees a whole occurrence");

    Some(BudgetKnob::Moved(rungs.map(Into::into)))
}

fn lamp_shading(shading: BenchLampShading) -> LampShading {
    match shading {
        BenchLampShading::Baked => LampShading::Baked,
        BenchLampShading::PerPixel => LampShading::PerPixel,
    }
}
