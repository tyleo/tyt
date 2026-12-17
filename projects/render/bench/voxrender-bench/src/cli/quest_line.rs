use crate::cli::QuestCommand;
use clap::{CommandFactory, Error as ClapError, Parser, error::ErrorKind};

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
    /// Parses `text` as a shell splits it into words. Empty text runs the
    /// gallery. Errors as clap does, and on text with an unclosed quote.
    pub fn read(text: &str) -> Result<Self, ClapError> {
        let mut words = shlex::split(text).ok_or_else(|| {
            Self::command().error(
                ErrorKind::InvalidValue,
                format!("the line {text:?} holds an unclosed quote"),
            )
        })?;

        if words.is_empty() {
            words.push(GALLERY.to_owned());
        }

        Self::try_parse_from(
            [Self::command().get_name().to_owned()]
                .into_iter()
                .chain(words),
        )
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        cli::{QuestCommand, QuestLine},
        settings::{BudgetKnob, QuestGallerySettings, QuestSceneSettings, QuestSettings},
    };
    use sky_json::{SkyColor, SkyEntry};
    use std::path::PathBuf;
    use voxrender::RenderReflections;
    use voxrender_bench_config::BenchConfig;

    /// The settings `text` gives under the built-in profiles.
    fn settings(text: &str) -> QuestSettings {
        let config = BenchConfig::layered([]);

        (QuestLine::read(text).unwrap().command)
            .settings(&config)
            .unwrap()
    }

    /// The gallery's settings `text` gives.
    fn gallery(text: &str) -> QuestGallerySettings {
        match settings(text) {
            QuestSettings::Gallery(gallery) => *gallery,
            QuestSettings::Scene(_) => panic!("{text:?} gave a scene"),
        }
    }

    /// The scene's settings `text` gives.
    fn scene(text: &str) -> QuestSceneSettings {
        match settings(text) {
            QuestSettings::Scene(scene) => scene,
            QuestSettings::Gallery(_) => panic!("{text:?} gave a gallery"),
        }
    }

    #[test]
    fn an_empty_line_runs_the_gallery_at_its_defaults() {
        let gallery = gallery("");

        assert_eq!(gallery.draw.detail, BudgetKnob::Moved([1.0, 1.4, 3.0]));
        assert_eq!(
            gallery.draw.history,
            Some(BudgetKnob::Moved([1.0, 0.7, 0.5]))
        );
        assert!(gallery.eyes.insets);
        assert_eq!(gallery.budget.late, Some([3, 45]));
        assert_eq!(
            gallery.sky.sky,
            Some(SkyEntry::File {
                path: PathBuf::from("sky/valley-noon.sky.json"),
                key: "valley-noon".to_owned(),
            })
        );

        // A sky of one color replaces the profile's sky.
        let flat = self::gallery("gallery --sky-background '#9EC6EA' --reflections hemisphere");

        assert_eq!(
            flat.sky.sky,
            Some(SkyEntry::color(SkyColor([0x9E, 0xC6, 0xEA, 255])))
        );
        assert_eq!(flat.sky.reflections, RenderReflections::Hemisphere);
    }

    #[test]
    fn a_scene_starts_from_its_own_defaults() {
        let scene = scene("scene S5 --walk 2");

        assert_eq!(scene.scene, "S5");
        assert_eq!(scene.draw.detail, 0.0);
        assert_eq!(scene.draw.history, None);
        assert!(!scene.eyes.insets);
        assert_eq!(scene.walk, Some(2.0));
    }

    #[test]
    fn a_flag_replaces_a_profile_s_kind_key() {
        let held = gallery("gallery --detail 2").draw;

        assert_eq!(held.detail, BudgetKnob::Held(2.0));
        assert_eq!(held.history, Some(BudgetKnob::Moved([1.0, 0.7, 0.5])));

        let moved =
            gallery("gallery --profile quest-ab-timing --detail-budget 1 2 3 --history-scale 0.9")
                .draw;

        assert_eq!(moved.detail, BudgetKnob::Moved([1.0, 2.0, 3.0]));
        assert_eq!(moved.history, Some(BudgetKnob::Held(0.9)));
    }

    #[test]
    fn a_scene_refuses_a_profile_s_budget_and_leaves_what_it_does_not_take() {
        let config = BenchConfig::layered([]);

        let error = (QuestLine::read("scene --profile quest-gallery")
            .unwrap()
            .command)
            .settings(&config)
            .unwrap_err()
            .to_string();

        assert_eq!(
            error,
            "the profile `quest-gallery` sets `detail` to a budget, which only the Quest gallery \
             takes"
        );

        // `quest-no-speedups` also sets the late cut, which only the gallery
        // takes.
        let scene = scene("scene --profile quest-no-speedups");

        assert!(!scene.eyes.insets);
        assert_eq!(scene.draw.turn_slack, 180.0);
    }

    #[test]
    fn quoted_stands_and_bare_flags_read() {
        let line = QuestLine::read(
            "gallery --profile quest-ab-timing --place '1 2 3 0 10 1' --place high \
             --place-seconds 5 --pin",
        )
        .unwrap();

        let QuestCommand::Gallery(read) = &line.command else {
            panic!("the line parsed to a scene");
        };

        assert_eq!(read.places.places, ["1 2 3 0 10 1", "high"]);
        assert_eq!(read.places.pin, Some(true));
        assert!((line.command).settings(&BenchConfig::layered([])).is_ok());
    }

    #[test]
    fn flags_that_exclude_each_other_or_another_subcommand_takes_are_refused() {
        for text in [
            "gallery --detail 1 --detail-budget 1 2 3",
            "gallery --history-scale 1 --history-budget 1 1 1",
            "scene --detail-budget 1 2 3",
            "gallery --detail=-1",
            "gallery 'S1",
        ] {
            assert!(QuestLine::read(text).is_err(), "{text:?} reads");
        }
    }
}
