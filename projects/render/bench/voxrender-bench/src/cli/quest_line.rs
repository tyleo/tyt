use crate::cli::{BenchApp, QuestCommand, parse_bench_line};
use clap::{CommandFactory, Error as ClapError, FromArgMatches, Parser, error::ErrorKind};
use std::ffi::OsString;
use voxrender_bench_config::BenchConfig;

/// The subcommand an empty line runs.
const GALLERY: &str = "gallery";

/// The Quest app's command line, as its launch's `args` extra holds it.
#[derive(Clone, Debug, Parser)]
#[command(name = "voxrender-bench-quest", version)]
pub struct QuestLine {
    #[command(subcommand)]
    pub command: QuestCommand,
}

impl QuestLine {
    /// Parses `text` as a shell splits it into words, under `config`'s
    /// profiles. Empty text runs the gallery. Errors as [`parse_bench_line`]
    /// does, and on text with an unclosed quote.
    pub fn read(config: &BenchConfig, text: &str) -> Result<Self, ClapError> {
        let mut words = shlex::split(text).ok_or_else(|| {
            Self::command().error(
                ErrorKind::InvalidValue,
                format!("the line {text:?} holds an unclosed quote"),
            )
        })?;

        if words.is_empty() {
            words.push(GALLERY.to_owned());
        }

        let words: Vec<_> = words.into_iter().map(OsString::from).collect();
        let matches = parse_bench_line(config, BenchApp::Quest, Self::command(), &words)?;

        Self::from_arg_matches(&matches)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::{BudgetKnob, QuestGallery};
    use sky_json::{SkyColor, SkyEntry};
    use std::path::PathBuf;
    use ty_preferences::DeserializePrefs;
    use voxrender::RenderReflections;
    use voxrender_bench_config::BenchLayerCodec;

    /// The built-ins under one layer of `json`.
    fn config(json: &str) -> BenchConfig {
        let layer = BenchLayerCodec
            .deserialize_prefs(json.as_bytes(), "")
            .unwrap()
            .unwrap();

        BenchConfig::layered([(PathBuf::from("/repo/.voxbenchconfig"), layer)])
    }

    /// The gallery `text` parses to.
    fn gallery(config: &BenchConfig, text: &str) -> QuestGallery {
        match QuestLine::read(config, text).unwrap().command {
            QuestCommand::Gallery(gallery) => *gallery,
            QuestCommand::Scene(_) => panic!("{text:?} parsed to a scene"),
        }
    }

    #[test]
    fn an_empty_line_runs_the_gallery_at_its_defaults() {
        let config = BenchConfig::layered([]);
        let gallery = gallery(&config, "");

        assert_eq!(
            gallery.detail().unwrap(),
            BudgetKnob::Moved([1.0, 1.4, 3.0])
        );
        assert_eq!(
            gallery.history().unwrap(),
            Some(BudgetKnob::Moved([1.0, 0.7, 0.5]))
        );
        assert!(gallery.eyes.insets);
        assert_eq!(gallery.budget.late().unwrap(), Some([3, 45]));
        assert!(!gallery.places.pin);
        assert_eq!(
            gallery.sky.sky,
            Some(SkyEntry::File {
                path: PathBuf::from("sky/valley-noon.sky.json"),
                key: "valley-noon".to_owned(),
            })
        );

        // A sky of one color drops the profile's sky.
        let flat = self::gallery(
            &config,
            "gallery --sky-background '#9EC6EA' --reflections hemisphere",
        );
        assert_eq!(flat.sky.sky, None);
        assert_eq!(
            flat.sky.sky_background,
            Some(SkyColor([0x9E, 0xC6, 0xEA, 255]))
        );
        assert_eq!(flat.sky.reflections, Some(RenderReflections::Hemisphere));
    }

    #[test]
    fn a_profile_s_sky_lands_beside_its_voxbenchconfig() {
        let config = config(
            r#"{ "profiles": { "noon": { "sky": { "kind": "file", "path": "sky/noon.sky.json", "key": "noon" } } } }"#,
        );

        assert_eq!(
            gallery(&config, "gallery --profile noon").sky.sky,
            Some(SkyEntry::File {
                path: PathBuf::from("/repo/sky/noon.sky.json"),
                key: "noon".to_owned(),
            })
        );
    }

    #[test]
    fn profiles_cascade_and_the_line_goes_over_them() {
        let config = config(
            r#"{ "profiles": {
                "a": { "detail": 2, "historyScale": 0.5 },
                "b": { "detail": 3 }
            } }"#,
        );

        let gallery = gallery(
            &config,
            "gallery --profile a --profile b --history-scale 0.6",
        );

        assert_eq!(gallery.detail().unwrap(), BudgetKnob::Held(3.0));
        assert_eq!(gallery.history().unwrap(), Some(BudgetKnob::Held(0.6)));
        assert_eq!(gallery.budget.gpu_aim, 7.0);
        assert!(gallery.draw.history);
        assert_eq!(gallery.budget.detail_budget, None);
        assert_eq!(gallery.budget.history_budget, None);
    }

    #[test]
    fn a_held_value_and_a_budget_go_over_each_other_by_layer() {
        let config = config(r#"{ "profiles": { "quest-moved": { "detailBudget": [1, 2, 4] } } }"#);

        let held = gallery(&config, "gallery --history-scale 0.9");

        assert_eq!(held.history().unwrap(), Some(BudgetKnob::Held(0.9)));
        assert_eq!(held.detail().unwrap(), BudgetKnob::Moved([1.0, 1.4, 3.0]));

        let timing = gallery(&config, "gallery --profile quest-ab-timing");

        assert_eq!(timing.history().unwrap(), Some(BudgetKnob::Held(0.7)));
        assert_eq!(timing.detail().unwrap(), BudgetKnob::Held(1.4));

        let moved = gallery(
            &config,
            "gallery --profile quest-ab-timing --profile quest-moved",
        );

        assert_eq!(moved.detail().unwrap(), BudgetKnob::Moved([1.0, 2.0, 4.0]));

        let line = gallery(
            &config,
            "gallery --profile quest-ab-timing --detail-budget 1 2 3",
        );

        assert_eq!(line.detail().unwrap(), BudgetKnob::Moved([1.0, 2.0, 3.0]));
        assert!(QuestLine::read(&config, "gallery --detail 1 --detail-budget 1 2 3").is_err());
    }

    #[test]
    fn a_scene_starts_from_its_own_defaults() {
        let config = BenchConfig::layered([]);

        let QuestCommand::Scene(scene) = QuestLine::read(&config, "scene S5 --walk 2")
            .unwrap()
            .command
        else {
            panic!("the line parsed to a gallery");
        };

        assert_eq!(scene.scene, "S5");
        assert_eq!(scene.draw.detail().unwrap(), 0.0);
        assert_eq!(scene.draw.history().unwrap(), None);
        assert!(!scene.eyes.insets);
        assert_eq!(scene.walk, Some(2.0));
    }

    #[test]
    fn quoted_stands_and_bare_flags_read() {
        let config = BenchConfig::layered([]);
        let gallery = gallery(
            &config,
            "gallery --place '1 2 3 0 10 1' --place high --place-seconds 5 --pin",
        );

        assert_eq!(gallery.places.places, ["1 2 3 0 10 1", "high"]);
        assert!(gallery.places.pin);
        assert!(gallery.places.places(&config).is_ok());
    }

    #[test]
    fn a_profile_that_misfits_is_refused() {
        let config = config(
            r#"{ "profiles": {
                "unknown": { "brightness": 2 },
                "listed": { "detail": [1, 2] },
                "short": { "detailBudget": [1, 2] },
                "bare": { "detailBudget": 2 }
            } }"#,
        );

        for name in ["unknown", "listed", "short", "bare", "missing"] {
            let read = QuestLine::read(&config, &format!("gallery --profile {name}"));

            assert!(read.is_err(), "{name} fits");
        }

        assert!(QuestLine::read(&config, "scene --detail-budget 1 2 3").is_err());
    }

    #[test]
    fn an_option_only_another_subcommand_takes_drops_out() {
        let config = config(r#"{ "profiles": { "sized": { "width": 640, "detail": 2 } } }"#);
        let sized = gallery(&config, "gallery --profile sized");

        assert_eq!(sized.detail().unwrap(), BudgetKnob::Held(2.0));

        let QuestCommand::Scene(scene) =
            QuestLine::read(&config, "scene --profile quest-no-speedups")
                .unwrap()
                .command
        else {
            panic!("the line parsed to a gallery");
        };

        assert!(!scene.eyes.insets);
        assert_eq!(scene.draw.turn_slack, 180.0);
    }

    #[test]
    fn every_built_in_profile_says_what_it_is_for() {
        let config = BenchConfig::layered([]);

        for (_, profiles) in config.profiles() {
            for (name, profile) in profiles {
                assert!(profile.description.is_some(), "{name} has no description");
            }
        }
    }
}
