use crate::{Error, GalleryPlaces, Result, StandPin, cli::StackedProfile};
use clap::{ArgAction, Args};
use voxrender_bench_config::{BenchConfig, BenchStand, PositiveF64};

/// Where a gallery's view stands once a model lands.
#[derive(Args, Clone, Debug)]
pub struct PlaceArgs {
    /// A stand the view moves to once a model lands. The stand is a stand's
    /// name, `table` with an optional count of times as large, or `x y z
    /// turn pitch scale` with an optional speed and then an optional spin.
    /// Each further stand follows the one before after `--place-seconds`.
    #[arg(value_name = "stand", long = "place")]
    pub places: Vec<String>,

    /// The seconds each stand holds before the next.
    #[arg(value_name = "seconds", long)]
    pub place_seconds: Option<PositiveF64>,

    /// Whether the stands hold the view still, in place of the controls and the
    /// head. With no stand, the view holds the table stand. Defaults to
    /// `false`.
    #[arg(
        value_name = "pin",
        long,
        action = ArgAction::Set,
        num_args = 0..=1,
        default_missing_value = "true"
    )]
    pub pin: Option<bool>,
}

impl PlaceArgs {
    /// The stands as `config` reads them. Errors on a stand that is neither
    /// a stand's name nor text [`BenchStand`] reads, and on stands
    /// [`GalleryPlaces::new`] rejects.
    pub(crate) fn places(
        &self,
        config: &BenchConfig,
        stacked: &StackedProfile,
    ) -> Result<GalleryPlaces> {
        let profile = &stacked.profile;

        let places = match self.places.as_slice() {
            [] => profile.place.as_deref().unwrap_or_default(),
            places => places,
        };

        let stands = (places.iter())
            .map(|text| stand(config, text))
            .collect::<Result<_>>()?;

        GalleryPlaces::new(
            stands,
            (self.place_seconds.or(profile.place_seconds)).map(f64::from),
            self.pin.or(profile.pin).unwrap_or(false),
        )
    }
}

/// The pin `text` holds: a stand's name in `config`, or text [`BenchStand`]
/// reads. Errors on text that is neither.
fn stand(config: &BenchConfig, text: &str) -> Result<StandPin> {
    let stand = match config.stand(text) {
        Some(stand) => stand,

        None => text.parse::<BenchStand>().map_err(|_| Error::Stand {
            text: text.to_owned(),
            names: config
                .stands()
                .map(|(name, _, _)| name.to_owned())
                .collect(),
        })?,
    };

    Ok(StandPin::from(stand))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use ty_preferences::DeserializePrefs;
    use voxrender_bench_config::BenchLayerCodec;

    #[test]
    fn a_stand_reads_by_name_or_by_its_numbers() {
        let layer = BenchLayerCodec
            .deserialize_prefs(br#"{ "stands": { "near": "1 2 3 0 10 1" } }"#, "")
            .unwrap()
            .unwrap();

        let config = BenchConfig::layered([(PathBuf::from("/repo/.voxbenchconfig"), layer)]);
        let near = stand(&config, "near").unwrap();

        assert_eq!(near, stand(&config, "1 2 3 0 10 1").unwrap());
        assert_eq!(
            stand(&config, "table").unwrap(),
            StandPin::Table { times: 1.0 }
        );
        assert!(matches!(stand(&config, "far"), Err(Error::Stand { .. })));
        assert!(matches!(stand(&config, ""), Err(Error::Stand { .. })));
    }
}
