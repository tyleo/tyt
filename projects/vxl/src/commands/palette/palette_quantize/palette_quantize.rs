use crate::{
    Dependencies, EditDocument, QuantizeArgs, QuantizeProfile, Result,
    commands::load_palette_quantize_profile_set, merge_profile, parse_id_selector,
};
use clap::Parser;
use voxcore::BVoxPalette;
use voxsmith::{
    operations::palette::quantize_palette,
    utilities::{IdSelector, resolve_palette_selectors},
};

/// Reduces each selected palette to at most `--max-materials` materials and
/// snaps every layer referencing it. Materials no voxel samples drop, and the
/// rest compact. A selected palette no live voxel samples errors.
/// `object voxels quantize` reduces what objects sample without changing the
/// palette.
#[derive(Clone, Debug, Parser)]
#[command(name = "quantize")]
pub struct PaletteQuantize {
    #[command(flatten)]
    document: EditDocument,

    /// Which palettes to quantize: an integer, an inclusive `a-b` range, or `*`
    /// for every palette. Repeatable; the union selects each palette once.
    #[arg(
        value_name = "palette",
        long,
        value_parser = parse_id_selector::<BVoxPalette>,
        default_value = "*"
    )]
    index: Vec<IdSelector<BVoxPalette>>,

    /// Applies saved quantize flags. A flag given here overrides the element it
    /// mirrors. The profiles come from each `.vxlconfig`'s
    /// `palette.quantize.profiles`, and `vxl profile palette quantize list`
    /// lists them.
    #[arg(value_name = "profile", long)]
    profile: Option<String>,

    #[command(flatten)]
    quantize: QuantizeArgs,
}

impl PaletteQuantize {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        let profile = match &self.profile {
            Some(name) => merge_profile(
                &load_palette_quantize_profile_set(&dependencies)?,
                name,
                QuantizeProfile::overlay,
            )?,

            None => QuantizeProfile::default(),
        };
        let options = self.quantize.resolve(&profile)?;

        self.document.edit(&dependencies, |main| {
            let palette_ids = resolve_palette_selectors(main, &self.index)?;

            Ok(quantize_palette(main, &palette_ids, &options)?)
        })
    }
}
