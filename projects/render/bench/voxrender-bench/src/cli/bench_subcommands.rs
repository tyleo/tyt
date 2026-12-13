use crate::cli::{BenchApp, DesktopGallery, DesktopView, QuestGallery, QuestScene};
use clap::{Args, Command};

/// Each bench app's subcommands that take profiles, beside the app.
pub fn bench_subcommands() -> Vec<(BenchApp, Command)> {
    vec![
        (
            BenchApp::Quest,
            QuestGallery::augment_args(Command::new("gallery")),
        ),
        (
            BenchApp::Quest,
            QuestScene::augment_args(Command::new("scene")),
        ),
        (
            BenchApp::Desktop,
            DesktopGallery::augment_args(Command::new("gallery")),
        ),
        (
            BenchApp::Desktop,
            DesktopView::augment_args(Command::new("view")),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::profile_defaults;
    use voxrender_bench_config::BenchConfig;

    #[test]
    fn the_subcommands_are_those_with_default_profiles() {
        let mut listed: Vec<_> = (bench_subcommands().into_iter())
            .map(|(app, command)| (app.to_string(), command.get_name().to_owned()))
            .collect();

        let mut defaults: Vec<_> = [BenchApp::Quest, BenchApp::Desktop]
            .into_iter()
            .flat_map(|app| {
                (app.defaults().iter()).map(move |(name, _)| (app.to_string(), (*name).to_owned()))
            })
            .collect();

        listed.sort();
        defaults.sort();
        assert_eq!(listed, defaults);
    }

    #[test]
    fn each_built_in_profile_fits_each_subcommand() {
        let config = BenchConfig::layered([]);

        for (app, subcommand) in bench_subcommands() {
            for (_, profiles) in config.profiles() {
                for (name, _) in profiles {
                    let fits = profile_defaults(&config, &subcommand, &[name.to_owned()], &[]);

                    assert!(
                        fits.is_ok(),
                        "{app} {}: {name}: {fits:?}",
                        subcommand.get_name()
                    );
                }
            }
        }
    }
}
