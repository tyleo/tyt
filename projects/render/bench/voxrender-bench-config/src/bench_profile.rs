use crate::{
    BenchLampShading, BenchReflections, DetailEntry, HistoryScaleEntry, NonNegativeF64, PageBytes,
    PartF64, PositiveF64,
};
use serde::{Deserialize, Serialize};
use sky_json::SkyEntry;
use std::{
    collections::BTreeMap,
    num::{NonZeroU32, NonZeroUsize},
};
use ty_preferences::{Description, Profile};

/// A named set of a bench app's settings, as a `.voxbenchconfig` holds it. An
/// unknown key errors at load.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct BenchProfile {
    /// Printed beside the profile name in the profile listings.
    pub description: Option<Description>,

    /// The profiles this profile builds on.
    pub based_on: Vec<String>,

    /// Mirrors `--detail` or `--detail-budget`, by its `kind`.
    pub detail: Option<DetailEntry>,

    /// Mirrors `--eye`.
    pub eye: Option<[f64; 3]>,

    /// Mirrors `--eyes-detail`.
    pub eyes_detail: Option<PositiveF64>,

    /// Mirrors `--gpu-aim`.
    pub gpu_aim: Option<PositiveF64>,

    /// Mirrors `--height`.
    pub height: Option<NonZeroU32>,

    /// Mirrors `--history`.
    pub history: Option<bool>,

    /// Mirrors `--history-scale` or `--history-budget`, by its `kind`.
    pub history_scale: Option<HistoryScaleEntry>,

    /// Mirrors `--insets`.
    pub insets: Option<bool>,

    /// Mirrors `--lamp-shading`.
    pub lamp_shading: Option<BenchLampShading>,

    /// Mirrors `--late-cut`.
    pub late_cut: Option<bool>,

    /// Mirrors `--late-frames`.
    pub late_frames: Option<[NonZeroUsize; 2]>,

    /// Mirrors `--light-shading`, by each light's index.
    pub light_shading: Option<BTreeMap<usize, BenchLampShading>>,

    /// Mirrors `--look-at`.
    pub look_at: Option<[f64; 3]>,

    /// Mirrors `--model`.
    pub model: Option<String>,

    /// Mirrors `--motion`.
    pub motion: Option<bool>,

    /// Mirrors `--mover-shadows`.
    pub mover_shadows: Option<bool>,

    /// Mirrors `--page-bytes`.
    pub page_bytes: Option<PageBytes>,

    /// Mirrors `--pin`.
    pub pin: Option<bool>,

    /// Mirrors `--place` per entry.
    pub place: Option<Vec<String>>,

    /// Mirrors `--place-seconds`.
    pub place_seconds: Option<PositiveF64>,

    /// Mirrors `--play-clips`.
    pub play_clips: Option<bool>,

    /// Mirrors `--reflections`.
    pub reflections: Option<BenchReflections>,

    /// Mirrors `--scale`.
    pub scale: Option<PartF64>,

    /// Mirrors `--seconds`.
    pub seconds: Option<PositiveF64>,

    /// Mirrors `--sky`, with its relative paths under the directory of the
    /// `.voxbenchconfig` holding the profile.
    pub sky: Option<SkyEntry>,

    /// Mirrors `--statistics`.
    pub statistics: Option<bool>,

    /// Mirrors `--tests`.
    pub tests: Option<bool>,

    /// Mirrors `--tile-lights`.
    pub tile_lights: Option<usize>,

    /// Mirrors `--tour`.
    pub tour: Option<PositiveF64>,

    /// Mirrors `--turn-slack`.
    pub turn_slack: Option<NonNegativeF64>,

    /// Mirrors `--walk`.
    pub walk: Option<PositiveF64>,

    /// Mirrors `--width`.
    pub width: Option<NonZeroU32>,
}

impl Profile for BenchProfile {
    fn description(&self) -> Option<&Description> {
        self.description.as_ref()
    }

    fn based_on(&self) -> &[String] {
        &self.based_on
    }
}

#[cfg(test)]
mod tests {
    use crate::{BenchProfile, DetailEntry, HistoryScaleEntry, NonNegativeF64, PartF64};

    /// The profile `json` holds, or the error it raises.
    fn profile(json: &str) -> Result<BenchProfile, String> {
        serde_json::from_str(json).map_err(|error| error.to_string())
    }

    #[test]
    fn a_detail_and_a_history_scale_take_a_kind_and_its_keys_alone() {
        let held = profile(
            r#"{
                "detail": { "kind": "held", "pixels": 1.4 },
                "historyScale": { "kind": "budget", "rungs": [1, 0.7, 0.5] }
            }"#,
        )
        .unwrap();
        let part = |part| PartF64::try_from(part).unwrap();

        assert_eq!(
            held.detail,
            Some(DetailEntry::Held {
                pixels: NonNegativeF64::try_from(1.4).unwrap()
            })
        );
        assert_eq!(
            held.history_scale,
            Some(HistoryScaleEntry::Budget {
                rungs: [part(1.0), part(0.7), part(0.5)]
            })
        );

        for (json, error) in [
            (r#"{ "detail": 1.4 }"#, "invalid type"),
            (
                r#"{ "detail": { "kind": "held" } }"#,
                "missing field `pixels`",
            ),
            (
                r#"{ "detail": { "kind": "held", "pixels": 1, "rungs": [1, 2, 3] } }"#,
                "unknown field `rungs`",
            ),
            (
                r#"{ "detail": { "kind": "budget", "rungs": [1, 2] } }"#,
                "invalid length 2",
            ),
            (
                r#"{ "historyScale": { "kind": "moved", "part": 1 } }"#,
                "unknown variant `moved`",
            ),
            (
                r#"{ "historyScale": { "kind": "held", "part": 1.5 } }"#,
                "must be over 0 and at most 1",
            ),
        ] {
            let refused = profile(json).unwrap_err();

            assert!(refused.contains(error), "{json}: {refused}");
        }
    }

    #[test]
    fn an_unknown_key_and_a_flag_only_key_error() {
        for json in [
            r#"{ "brightness": 2 }"#,
            r#"{ "detailBudget": [1, 1.4, 3] }"#,
            r##"{ "skyBackground": "#DFDFDF" }"##,
        ] {
            assert!(
                profile(json).unwrap_err().contains("unknown field"),
                "{json}"
            );
        }
    }
}
