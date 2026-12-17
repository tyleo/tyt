use crate::{Error, Result};
use std::collections::BTreeMap;
use ty_preferences::{ProfileMerge, ProfileOrigin, ProfileSet};
use voxrender_bench_config::{BenchConfig, BenchProfile};

/// A line's profiles merged into one, with the subcommand's default profile
/// beneath the line's `--profile`s.
#[derive(Clone, Debug)]
pub struct StackedProfile {
    /// The settings the profiles set.
    pub profile: BenchProfile,

    /// Each key the profiles set beside the profile whose value stands.
    setters: BTreeMap<String, String>,
}

impl StackedProfile {
    /// Stacks the profiles `names` over the default profile `default`. A
    /// built-in profile's sky keeps its relative paths for the app to place.
    pub fn new(config: &BenchConfig, default: &str, names: &[String]) -> Result<Self> {
        for (position, name) in (0..).zip(names) {
            if names[..position].contains(name) {
                return Err(Error::ProfileTwice(name.clone()));
            }
        }

        let profiles = config.profile_set();
        let mut profile = BenchProfile::default();
        let default = [default.to_owned()];
        let mut setters = land(profiles, "the subcommand", &[], &default, &mut profile)?;

        setters.extend(land(profiles, "--profile", &default, names, &mut profile)?);

        Ok(StackedProfile { profile, setters })
    }

    /// The error for the value at `key`, which a profile set, failing to fit
    /// the command for `reason`.
    pub fn misfit(&self, key: &'static str, reason: impl Into<String>) -> Error {
        Error::Misfit {
            profile: (self.setters.get(key))
                .expect("a profile set the value")
                .clone(),
            key,
            reason: reason.into(),
        }
    }
}

/// Lands the profiles `names`, which `origin` asks for, over `stacked` and over
/// the profiles `beneath`, which `stacked` already holds. Returns each key
/// `names` set beside the profile whose value stands.
fn land(
    profiles: &ProfileSet<BenchProfile>,
    origin: &str,
    beneath: &[String],
    names: &[String],
    stacked: &mut BenchProfile,
) -> Result<BTreeMap<String, String>> {
    let mut merge = ProfileMerge::new(profiles);

    for name in beneath {
        merge.land(origin, name, None).map_err(Error::Profile)?;
    }

    for name in names {
        for (landed, member) in merge.land(origin, name, None).map_err(Error::Profile)? {
            overlay(&mut merge, &landed, member, stacked);

            if let Some(sky) = &member.sky
                && merge.claim(None, &landed, "sky")
            {
                let (supplier, _) = profiles
                    .get_with_origin(origin, &landed)
                    .expect("a landed profile is defined");

                stacked.sky = Some(match supplier {
                    ProfileOrigin::BuiltIn => sky.clone(),

                    ProfileOrigin::File(config) => sky.clone().under(
                        config
                            .parent()
                            .expect("a `.voxbenchconfig` sits in a directory"),
                    ),
                });
            }
        }
    }

    merge.finish().map_err(Error::Profile)
}

/// Lays each setting the landed profile `name` sets, besides its sky, over
/// `stacked`.
fn overlay(
    merge: &mut ProfileMerge<'_, BenchProfile>,
    name: &str,
    member: &BenchProfile,
    stacked: &mut BenchProfile,
) {
    merge.overlay(None, name, "detail", &member.detail, &mut stacked.detail);
    merge.overlay(None, name, "eye", &member.eye, &mut stacked.eye);
    merge.overlay(
        None,
        name,
        "eyesDetail",
        &member.eyes_detail,
        &mut stacked.eyes_detail,
    );
    merge.overlay(None, name, "gpuAim", &member.gpu_aim, &mut stacked.gpu_aim);
    merge.overlay(None, name, "height", &member.height, &mut stacked.height);
    merge.overlay(None, name, "history", &member.history, &mut stacked.history);
    merge.overlay(
        None,
        name,
        "historyScale",
        &member.history_scale,
        &mut stacked.history_scale,
    );
    merge.overlay(None, name, "insets", &member.insets, &mut stacked.insets);
    merge.overlay(
        None,
        name,
        "lampShading",
        &member.lamp_shading,
        &mut stacked.lamp_shading,
    );
    merge.overlay(
        None,
        name,
        "lateCut",
        &member.late_cut,
        &mut stacked.late_cut,
    );
    merge.overlay(
        None,
        name,
        "lateFrames",
        &member.late_frames,
        &mut stacked.late_frames,
    );
    merge.overlay(
        None,
        name,
        "lightShading",
        &member.light_shading,
        &mut stacked.light_shading,
    );
    merge.overlay(None, name, "lookAt", &member.look_at, &mut stacked.look_at);
    merge.overlay(None, name, "model", &member.model, &mut stacked.model);
    merge.overlay(None, name, "motion", &member.motion, &mut stacked.motion);
    merge.overlay(
        None,
        name,
        "moverShadows",
        &member.mover_shadows,
        &mut stacked.mover_shadows,
    );
    merge.overlay(
        None,
        name,
        "pageBytes",
        &member.page_bytes,
        &mut stacked.page_bytes,
    );
    merge.overlay(None, name, "pin", &member.pin, &mut stacked.pin);
    merge.overlay(None, name, "place", &member.place, &mut stacked.place);
    merge.overlay(
        None,
        name,
        "placeSeconds",
        &member.place_seconds,
        &mut stacked.place_seconds,
    );
    merge.overlay(
        None,
        name,
        "playClips",
        &member.play_clips,
        &mut stacked.play_clips,
    );
    merge.overlay(
        None,
        name,
        "reflections",
        &member.reflections,
        &mut stacked.reflections,
    );
    merge.overlay(None, name, "scale", &member.scale, &mut stacked.scale);
    merge.overlay(None, name, "seconds", &member.seconds, &mut stacked.seconds);
    merge.overlay(
        None,
        name,
        "statistics",
        &member.statistics,
        &mut stacked.statistics,
    );
    merge.overlay(None, name, "tests", &member.tests, &mut stacked.tests);
    merge.overlay(
        None,
        name,
        "tileLights",
        &member.tile_lights,
        &mut stacked.tile_lights,
    );
    merge.overlay(None, name, "tour", &member.tour, &mut stacked.tour);
    merge.overlay(
        None,
        name,
        "turnSlack",
        &member.turn_slack,
        &mut stacked.turn_slack,
    );
    merge.overlay(None, name, "walk", &member.walk, &mut stacked.walk);
    merge.overlay(None, name, "width", &member.width, &mut stacked.width);
}

#[cfg(test)]
mod tests {
    use crate::{Error, Result, cli::StackedProfile};
    use sky_json::SkyEntry;
    use std::path::PathBuf;
    use ty_preferences::DeserializePrefs;
    use voxrender_bench_config::{
        BenchConfig, BenchLayerCodec, DetailEntry, NonNegativeF64, PositiveF64,
    };

    /// The built-ins under a `.voxbenchconfig` of `json` in `/repo`.
    fn config(json: &str) -> BenchConfig {
        let layer = BenchLayerCodec
            .deserialize_prefs(json.as_bytes(), "")
            .unwrap()
            .unwrap();

        BenchConfig::layered([(PathBuf::from("/repo/.voxbenchconfig"), layer)])
    }

    /// The Quest gallery's profiles `names` stacked under `config`.
    fn stack(config: &BenchConfig, names: &[&str]) -> Result<StackedProfile> {
        let names: Vec<_> = names.iter().map(|name| (*name).to_owned()).collect();

        StackedProfile::new(config, "quest-gallery", &names)
    }

    /// A held detail of `pixels`.
    fn held(pixels: f64) -> Option<DetailEntry> {
        Some(DetailEntry::Held {
            pixels: NonNegativeF64::try_from(pixels).unwrap(),
        })
    }

    #[test]
    fn the_default_profile_sits_beneath_every_profile() {
        let config = BenchConfig::layered([]);

        let bare = stack(&config, &[]).unwrap().profile;
        assert!(matches!(bare.detail, Some(DetailEntry::Budget { .. })));

        // `quest-ab-timing` and the default `quest-gallery` both set the
        // detail, and the profile's value wins.
        let timing = stack(&config, &["quest-ab-timing"]).unwrap().profile;
        assert_eq!(timing.detail, held(1.4));
        assert_eq!(timing.gpu_aim, PositiveF64::try_from(7.0).ok());
    }

    #[test]
    fn a_profile_that_reaches_a_base_of_the_default_keeps_the_default_s_values() {
        let config = config(r#"{ "profiles": { "mine": { "basedOn": ["gallery"], "tour": 5 } } }"#);

        for names in [&["gallery"][..], &["mine"]] {
            let stacked = stack(&config, names).unwrap().profile;

            assert!(
                matches!(stacked.detail, Some(DetailEntry::Budget { .. })),
                "{names:?}"
            );
        }

        // `gallery` already sits beneath the `--profile`s, so `mine` sets no
        // detail to clash with `quest-ab-timing`'s.
        let timing = stack(&config, &["quest-ab-timing", "mine"])
            .unwrap()
            .profile;

        assert_eq!(timing.detail, held(1.4));
        assert_eq!(timing.tour, PositiveF64::try_from(5.0).ok());
    }

    #[test]
    fn a_profile_s_kind_beats_its_base_s_other_kind_in_any_order() {
        let config = config(
            r#"{ "profiles": {
                "base": { "detail": { "kind": "budget", "rungs": [1, 2, 4] }, "insets": false },
                "top": { "basedOn": ["base"], "detail": { "kind": "held", "pixels": 2 } }
            } }"#,
        );

        for names in [["base", "top"], ["top", "base"]] {
            let stacked = stack(&config, &names).unwrap().profile;

            assert_eq!(stacked.detail, held(2.0));
            assert_eq!(stacked.insets, Some(false));
        }
    }

    #[test]
    fn profiles_side_by_side_that_set_one_setting_error() {
        let error = stack(
            &BenchConfig::layered([]),
            &["quest-ab-timing", "full-quality"],
        )
        .unwrap_err()
        .to_string();

        assert!(
            error.contains(
                "the profiles `quest-ab-timing` and `full-quality` both set detail, and neither \
                 imports the other"
            ),
            "{error}"
        );
    }

    #[test]
    fn a_name_listed_twice_and_an_undefined_name_error() {
        let config = BenchConfig::layered([]);

        assert!(matches!(
            stack(&config, &["scene", "scene"]),
            Err(Error::ProfileTwice(name)) if name == "scene"
        ));

        let error = stack(&config, &["missing"]).unwrap_err().to_string();
        assert!(
            error.contains("--profile asks for the profile `missing`"),
            "{error}"
        );
    }

    #[test]
    fn a_sky_s_paths_land_beside_the_voxbenchconfig_holding_its_profile() {
        let config = config(
            r#"{ "profiles": {
                "noon": { "sky": { "kind": "file", "path": "sky/noon.sky.json", "key": "noon" } }
            } }"#,
        );
        let sky = |names: &[&str]| stack(&config, names).unwrap().profile.sky;

        assert_eq!(
            sky(&["noon"]),
            Some(SkyEntry::File {
                path: PathBuf::from("/repo/sky/noon.sky.json"),
                key: "noon".to_owned(),
            })
        );
        assert_eq!(
            sky(&[]),
            Some(SkyEntry::File {
                path: PathBuf::from("sky/valley-noon.sky.json"),
                key: "valley-noon".to_owned(),
            })
        );
    }
}
