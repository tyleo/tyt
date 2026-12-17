use crate::{
    CliValue, Dependencies, Error, Result, VoxjEncodingOptions, WriteFile, cli_value_parser,
    commands::{GridResolutionOptions, SdfDocVoxelizeProfile, load_sdf_doc_voxelize_profile_set},
    flag_or_profile, merge_profile, warn_slashed_names,
};
use clap::{ArgAction, Parser};
use sdfconv::{LoadOptions, ReadFormat, load};
use std::path::PathBuf;
use ty_preferences::ProfileMerge;
use voxconv::{save, voxj::EditStateMode};
use voxsmith::{
    dependencies::DependenciesImpl as VoxsmithDependenciesImpl,
    operations::sdf_doc::{
        SdfSampleOptions, SdfTileOptions, report, sample, tiled_vox_main, to_vox_main,
    },
    utilities::{FillMode, FlattenMode, GridResolution, VoxelFrame},
};

/// Samples an `.sdfj` document on a voxel grid into a Voxel Json document.
#[derive(Clone, Debug, Parser)]
#[command(name = "voxelize")]
pub struct SdfDocVoxelize {
    /// The input `.sdfj` or `.sdfjz` document.
    #[arg(value_name = "input")]
    input: PathBuf,

    /// The output `.voxj` or `.voxjz` document to write. Defaults to the input
    /// path with a `.voxj` extension, or `.voxjz` when `--format zip`.
    #[arg(value_name = "output")]
    output: Option<PathBuf>,

    #[command(flatten)]
    resolution_options: GridResolutionOptions,

    /// The frame each part's object grid is built in. Defaults to `world`.
    #[arg(value_name = "frame", long, value_parser = cli_value_parser::<VoxelFrame>())]
    frame: Option<VoxelFrame>,

    /// How much of each part the part's object keeps. Defaults to `solid`.
    #[arg(value_name = "fill-mode", long, value_parser = cli_value_parser::<FillMode>())]
    fill_mode: Option<FillMode>,

    /// How much of the part hierarchy the document flattens. Flattening
    /// requires `--frame world`. Defaults to `none`.
    #[arg(
        value_name = "flatten",
        long,
        value_parser = cli_value_parser::<FlattenMode>()
    )]
    flatten: Option<FlattenMode>,

    /// Prints a line for the model, each part, each step, and each piece, and
    /// writes the lines to the output's stem with `-report.txt` beside it. A
    /// flipbook shows its rest frame, then each frame. `--report` alone turns
    /// the report on, and `--report false` turns off a profile's report.
    /// Defaults to `false`.
    #[arg(
        value_name = "report",
        long,
        num_args = 0..=1,
        default_missing_value = "true",
        action = ArgAction::Set
    )]
    report: Option<bool>,

    /// Samples each part in cubes this many cells on a side, one cube at a
    /// time, so a part can pass the 2^27-cell grid cap. Writes an object per
    /// cube. Needs `--frame world`, `--flatten none`, and `--report false`.
    /// Errors on a flipbook part.
    #[arg(value_name = "tile", long)]
    tile: Option<u32>,

    /// Applies saved voxelize flags. A flag given here overrides the element it
    /// mirrors, and `--resolution` or `--voxel-size` overrides `resolution`.
    /// The profiles come from each `.vxlconfig`'s `sdfDoc.voxelize.profiles`,
    /// and `vxl profile sdf-doc voxelize list` lists them.
    #[arg(value_name = "profile", long)]
    profile: Option<String>,

    #[command(flatten)]
    encoding_options: VoxjEncodingOptions,
}

/// The settings a run takes from its flags over its profile.
#[derive(Debug, PartialEq)]
struct Settings {
    sample: SdfSampleOptions,

    fill_mode: FillMode,

    report: bool,

    /// The tile edge in cells, for a tiled run.
    tile: Option<u32>,
}

impl SdfDocVoxelize {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        let profile = match &self.profile {
            Some(name) => merge_profile(
                &load_sdf_doc_voxelize_profile_set(&dependencies)?,
                name,
                overlay_profile,
            )?,

            None => SdfDocVoxelizeProfile::default(),
        };
        let settings = self.resolve(&profile)?;

        // A sampled model has neither a source ext to carry nor an editor
        // build volume to record.
        let (format, output) = self.encoding_options.resolve_output(
            &self.input,
            self.output,
            false,
            EditStateMode::Never,
        );

        let main = load(
            &dependencies,
            ReadFormat::Sdfj,
            &self.input,
            LoadOptions { embed_fonts: true },
        )?;
        // A tiled run holds no grids for the report to read.
        let (document, sampling) = match settings.tile {
            Some(tile) => (
                tiled_vox_main(
                    &VoxsmithDependenciesImpl,
                    &main,
                    &SdfTileOptions {
                        resolution: settings.sample.resolution,
                        fill_mode: settings.fill_mode,
                        tile,
                    },
                )?,
                None,
            ),

            None => {
                let sampling = sample(&VoxsmithDependenciesImpl, &main, &settings.sample)?;
                (
                    to_vox_main(&main, &sampling, settings.fill_mode)?,
                    Some(sampling),
                )
            }
        };

        warn_slashed_names(&dependencies, document.state())?;

        save(&dependencies, &format, document, &output)?;

        if settings.report {
            let sampling = sampling.expect("a run that reports samples untiled");

            // The report reads the grids of the world frame under either
            // frame.
            let world = match sampling.frame {
                VoxelFrame::World => sampling,

                VoxelFrame::Local => sample(
                    &VoxsmithDependenciesImpl,
                    &main,
                    &SdfSampleOptions {
                        frame: VoxelFrame::World,
                        record_writes: true,
                        ..settings.sample
                    },
                )?,
            };

            let name = output
                .file_name()
                .expect("an output path names a file")
                .to_string_lossy();
            let stem = output
                .file_stem()
                .expect("an output path names a file")
                .to_string_lossy();

            let report = report(&main, &world, settings.fill_mode, &name)?;

            WriteFile::write_file(
                &dependencies,
                &output.with_file_name(format!("{stem}-report.txt")),
                report.as_bytes(),
            )?;
            dependencies.write_stdout(report.as_bytes())?;
        }

        Ok(())
    }

    /// The settings these flags set over `profile`. A flag overrides the
    /// element it mirrors. Errors on flattening beside `--frame local`, and
    /// on tiling beside `--frame local`, flattening, or the report.
    fn resolve(&self, profile: &SdfDocVoxelizeProfile) -> Result<Settings> {
        let resolution = self
            .resolution_options
            .resolve()?
            .or(profile.resolution.map(GridResolution::from))
            .unwrap_or(GridResolution::VoxelSize(1.0));

        let frame = flag_or_profile(self.frame, profile.frame, VoxelFrame::World);

        let flatten = flag_or_profile(self.flatten, profile.flatten, FlattenMode::None);

        if flatten != FlattenMode::None && frame == VoxelFrame::Local {
            return Err(Error::usage(format!(
                "--flatten {} needs --frame world",
                flatten.name()
            )));
        }

        let report = self.report.or(profile.report).unwrap_or(false);
        let tile = self.tile.or(profile.tile.map(|tile| tile.0));

        if tile.is_some() {
            if frame == VoxelFrame::Local {
                return Err(Error::usage("--tile needs --frame world"));
            }

            if flatten != FlattenMode::None {
                return Err(Error::usage("--tile needs --flatten none"));
            }

            if report {
                return Err(Error::usage("--tile needs --report false"));
            }
        }

        Ok(Settings {
            // Under the local frame the report samples the world frame again.
            sample: SdfSampleOptions {
                resolution,
                frame,
                flatten,
                record_writes: report && frame == VoxelFrame::World,
            },
            fill_mode: flag_or_profile(self.fill_mode, profile.fill_mode, FillMode::Solid),
            report,
            tile,
        })
    }
}

/// Copies each setting of the landed profile `name` whose claim in `merge`
/// stands into `merged`.
fn overlay_profile(
    merged: &mut SdfDocVoxelizeProfile,
    name: &str,
    profile: &SdfDocVoxelizeProfile,
    merge: &mut ProfileMerge<'_, SdfDocVoxelizeProfile>,
) {
    merge.overlay(
        None,
        name,
        "resolution",
        &profile.resolution,
        &mut merged.resolution,
    );
    merge.overlay(None, name, "frame", &profile.frame, &mut merged.frame);
    merge.overlay(
        None,
        name,
        "fillMode",
        &profile.fill_mode,
        &mut merged.fill_mode,
    );
    merge.overlay(None, name, "flatten", &profile.flatten, &mut merged.flatten);
    merge.overlay(None, name, "report", &profile.report, &mut merged.report);
    merge.overlay(None, name, "tile", &profile.tile, &mut merged.tile);
}

#[cfg(test)]
mod tests {
    use crate::{
        Result,
        commands::{SdfDocVoxelize, sdf_doc::sdf_doc_voxelize::sdf_doc_voxelize::Settings},
    };
    use clap::Parser;
    use std::num::NonZeroU32;
    use voxsmith::utilities::{
        FillMode, FlattenMode, GridResolution, ResolutionReference, VoxelFrame,
    };

    /// The settings an `sdf-doc voxelize` invocation of the
    /// whitespace-separated `flags` resolves to over the profile `json`
    /// defines.
    fn resolve(flags: &str, json: &str) -> Result<Settings> {
        let argv = format!("voxelize chair.sdfj {flags}");
        SdfDocVoxelize::try_parse_from(argv.split_whitespace())
            .unwrap()
            .resolve(&serde_json::from_str(json).unwrap())
    }

    #[test]
    fn the_settings_default_to_one_meter_solid_world_cells() {
        let settings = resolve("", "{}").unwrap();

        assert_eq!(settings.sample.resolution, GridResolution::VoxelSize(1.0));
        assert_eq!(settings.sample.frame, VoxelFrame::World);
        assert_eq!(settings.fill_mode, FillMode::Solid);
        assert_eq!(settings.sample.flatten, FlattenMode::None);
        assert!(!settings.report);
    }

    #[test]
    fn either_size_flag_replaces_the_profile_resolution() {
        let settings = resolve(
            "--resolution longest-world 32",
            r#"{ "resolution": { "kind": "voxel-size", "size": 0.025 } }"#,
        )
        .unwrap();

        assert_eq!(
            settings.sample.resolution,
            GridResolution::ReferenceCount {
                reference: ResolutionReference::LongestWorld,
                count: NonZeroU32::new(32).unwrap(),
            }
        );
    }

    #[test]
    fn flattening_beside_the_local_frame_errors() {
        for (flags, profile, message) in [
            (
                "--flatten nodes --frame local",
                "{}",
                "--flatten nodes needs --frame world",
            ),
            (
                "--frame local",
                r#"{ "flatten": "objects" }"#,
                "--flatten objects needs --frame world",
            ),
        ] {
            let error = resolve(flags, profile).unwrap_err().to_string();
            assert!(error.contains(message), "{error}");
        }
    }

    #[test]
    fn a_tile_comes_from_the_flag_over_the_profile() {
        let tile = |flags, json| resolve(flags, json).unwrap().tile;

        assert_eq!(tile("", "{}"), None);
        assert_eq!(tile("", r#"{ "tile": 64 }"#), Some(64));
        assert_eq!(tile("--tile 128", r#"{ "tile": 64 }"#), Some(128));
    }

    #[test]
    fn tiling_beside_the_local_frame_flattening_or_the_report_errors() {
        for (flags, profile, message) in [
            (
                "--tile 64 --frame local",
                "{}",
                "--tile needs --frame world",
            ),
            (
                "--flatten nodes",
                r#"{ "tile": 64 }"#,
                "--tile needs --flatten none",
            ),
            ("--tile 64 --report", "{}", "--tile needs --report false"),
        ] {
            let error = resolve(flags, profile).unwrap_err().to_string();
            assert!(error.contains(message), "{error}");
        }
    }
}
