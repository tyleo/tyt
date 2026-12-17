use crate::{
    CliValue, Dependencies, Error, MeshInput, NoneOr, Result, Rgba, VoxjEncodingOptions,
    cli_value_parser,
    commands::{GridResolutionOptions, MeshDocVoxelizeProfile, load_mesh_doc_voxelize_profile_set},
    flag_or_profile, merge_profile, warn_slashed_names,
};
use clap::Parser;
use meshconv::load;
use std::path::PathBuf;
use ty_preferences::ProfileMerge;
use voxconv::{save, voxj::EditStateMode};
use voxsmith::{
    dependencies::DependenciesImpl as VoxsmithDependenciesImpl,
    operations::mesh_doc::{
        MaterialMode, OutOfRangeProperty, SurfaceMode, VoxelScale, VoxelizeOptions, voxelize,
    },
    utilities::{FillMode, FlattenMode, GridResolution, VoxelFrame},
};

/// Rasterizes a mesh into voxel objects, the inverse of `object mesh`.
#[derive(Clone, Debug, Parser)]
#[command(name = "voxelize")]
pub struct MeshDocVoxelize {
    #[command(flatten)]
    input: MeshInput,

    /// The output `.voxj` or `.voxjz` document to write. Defaults to the input
    /// path with a `.voxj` extension, or `.voxjz` when `--format zip`.
    #[arg(value_name = "output")]
    output: Option<PathBuf>,

    #[command(flatten)]
    resolution_options: GridResolutionOptions,

    /// The frame each object's grid is built in. Defaults to `world`.
    #[arg(value_name = "frame", long, value_parser = cli_value_parser::<VoxelFrame>())]
    frame: Option<VoxelFrame>,

    /// What happens to a placing node's scale. Defaults to `bake`.
    #[arg(value_name = "scale", long, value_parser = cli_value_parser::<VoxelScale>())]
    scale: Option<VoxelScale>,

    /// How much of the hierarchy the document flattens. Flattening requires
    /// `--frame world` and `--scale bake`. Defaults to `none`.
    #[arg(
        value_name = "flatten",
        long,
        value_parser = cli_value_parser::<FlattenMode>()
    )]
    flatten: Option<FlattenMode>,

    /// How the mesh fills the grid, independent of `--material-mode`. `solid`
    /// needs a watertight mesh. Defaults to `solid`.
    #[arg(value_name = "fill-mode", long, value_parser = cli_value_parser::<FillMode>())]
    fill_mode: Option<FillMode>,

    /// How the surface is found, independent of `--fill-mode`. Defaults to
    /// `center-inside`.
    #[arg(
        value_name = "surface-mode",
        long,
        value_parser = cli_value_parser::<SurfaceMode>()
    )]
    surface_mode: Option<SurfaceMode>,

    /// Where each voxel's color comes from, independent of `--fill-mode`.
    /// Defaults to `auto`.
    #[arg(
        value_name = "material-mode",
        long,
        value_parser = cli_value_parser::<MaterialMode>()
    )]
    material_mode: Option<MaterialMode>,

    /// Fill color as a `#RRGGBBAA` hex color, or `none`. Under
    /// `--material-mode flat` it paints every voxel, white when `none`. Under
    /// `--fill-mode solid` it paints a body's interior, the nearest surface
    /// color when `none`. Rejected on a sampling-mode surface, which samples
    /// every voxel. Defaults to `none`.
    #[arg(value_name = "fill-color", long)]
    fill_color: Option<NoneOr<Rgba>>,

    /// What a source material value outside its property's range does, such
    /// as a `metallic` above `1`. Defaults to `error`.
    #[arg(
        value_name = "out-of-range-property",
        long,
        value_parser = cli_value_parser::<OutOfRangeProperty>()
    )]
    out_of_range_property: Option<OutOfRangeProperty>,

    /// Applies saved voxelize flags. A flag given here overrides the element it
    /// mirrors, and `--resolution` or `--voxel-size` overrides `resolution`.
    /// The profiles come from each `.vxlconfig`'s `meshDoc.voxelize.profiles`,
    /// and `vxl profile mesh-doc voxelize list` lists them.
    #[arg(value_name = "profile", long)]
    profile: Option<String>,

    #[command(flatten)]
    encoding_options: VoxjEncodingOptions,
}

impl MeshDocVoxelize {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        let profile = match &self.profile {
            Some(name) => merge_profile(
                &load_mesh_doc_voxelize_profile_set(&dependencies)?,
                name,
                overlay_profile,
            )?,

            None => MeshDocVoxelizeProfile::default(),
        };
        let options = self.resolve(&profile)?;

        // A voxelized mesh has neither a source ext to carry nor an editor
        // build volume to record.
        let (format, output) = self.encoding_options.resolve_output(
            &self.input.path,
            self.output,
            false,
            EditStateMode::Never,
        );

        let from = self.input.resolve_format()?;

        let document = load(&dependencies, from, &self.input.path)?;

        let main = voxelize(&VoxsmithDependenciesImpl, &document, &options)?;

        warn_slashed_names(&dependencies, main.state())?;

        Ok(save(&dependencies, &format, main, &output)?)
    }

    /// The [`VoxelizeOptions`] these flags set over `profile`, each flag
    /// overriding the element it mirrors. Errors on a combination the
    /// voxelizer would reject or ignore.
    fn resolve(&self, profile: &MeshDocVoxelizeProfile) -> Result<VoxelizeOptions> {
        let resolution = self
            .resolution_options
            .resolve()?
            .or(profile.resolution.map(GridResolution::from))
            .unwrap_or(GridResolution::VoxelSize(1.0));

        let stem = self
            .input
            .path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("voxelized");

        let options = VoxelizeOptions {
            resolution,
            frame: flag_or_profile(self.frame, profile.frame, VoxelFrame::World),
            scale: flag_or_profile(self.scale, profile.scale, VoxelScale::Bake),
            flatten: flag_or_profile(self.flatten, profile.flatten, FlattenMode::None),
            surface_mode: flag_or_profile(
                self.surface_mode,
                profile.surface_mode,
                SurfaceMode::CenterInside,
            ),
            fill_mode: flag_or_profile(self.fill_mode, profile.fill_mode, FillMode::Solid),
            material_mode: flag_or_profile(
                self.material_mode,
                profile.material_mode,
                MaterialMode::Auto,
            ),
            fill_color: (self.fill_color)
                .or(profile.fill_color)
                .and_then(NoneOr::value)
                .map(|color| color.0),
            fallback_name: Some(stem.to_owned()),
            out_of_range_property: flag_or_profile(
                self.out_of_range_property,
                profile.out_of_range_property,
                OutOfRangeProperty::Error,
            ),
        };

        validate_fill_color(&options)?;
        validate_reference(&options)?;
        validate_flatten(&options)?;

        Ok(options)
    }
}

/// Copies each setting of the landed profile `name` whose claim in `merge`
/// stands into `merged`.
fn overlay_profile(
    merged: &mut MeshDocVoxelizeProfile,
    name: &str,
    profile: &MeshDocVoxelizeProfile,
    merge: &mut ProfileMerge<'_, MeshDocVoxelizeProfile>,
) {
    merge.overlay(
        None,
        name,
        "resolution",
        &profile.resolution,
        &mut merged.resolution,
    );
    merge.overlay(None, name, "frame", &profile.frame, &mut merged.frame);
    merge.overlay(None, name, "scale", &profile.scale, &mut merged.scale);
    merge.overlay(None, name, "flatten", &profile.flatten, &mut merged.flatten);
    merge.overlay(
        None,
        name,
        "fillMode",
        &profile.fill_mode,
        &mut merged.fill_mode,
    );
    merge.overlay(
        None,
        name,
        "surfaceMode",
        &profile.surface_mode,
        &mut merged.surface_mode,
    );
    merge.overlay(
        None,
        name,
        "materialMode",
        &profile.material_mode,
        &mut merged.material_mode,
    );
    merge.overlay(
        None,
        name,
        "fillColor",
        &profile.fill_color,
        &mut merged.fill_color,
    );
    merge.overlay(
        None,
        name,
        "outOfRangeProperty",
        &profile.out_of_range_property,
        &mut merged.out_of_range_property,
    );
}

/// Rejects a `--fill-color` that a sampling-mode surface shell would drop.
fn validate_fill_color(options: &VoxelizeOptions) -> Result<()> {
    if options.fill_color.is_some()
        && options.fill_mode == FillMode::Surface
        && options.material_mode != MaterialMode::Flat
    {
        return Err(Error::usage(
            "--fill-color has no effect with --fill-mode surface and a sampling \
             --material-mode; it applies under --material-mode flat or --fill-mode solid",
        ));
    }

    Ok(())
}

/// Rejects a world `--resolution` reference under `--scale keep`, which leaves
/// no world voxel size to divide.
fn validate_reference(options: &VoxelizeOptions) -> Result<()> {
    if let GridResolution::ReferenceCount { reference, .. } = options.resolution
        && reference.is_world()
        && options.scale == VoxelScale::Keep
    {
        return Err(Error::usage(format!(
            "--resolution {} measures world space, which --scale keep does not voxelize in; \
             use an object reference or --voxel-size",
            reference.name()
        )));
    }

    Ok(())
}

/// Rejects a `--flatten` outside `--frame world` and `--scale bake`. The
/// objects share no one grid there.
fn validate_flatten(options: &VoxelizeOptions) -> Result<()> {
    if options.flatten != FlattenMode::None
        && (options.frame != VoxelFrame::World || options.scale != VoxelScale::Bake)
    {
        return Err(Error::usage(format!(
            "--flatten {} needs --frame world and --scale bake",
            options.flatten.name()
        )));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::{
        Result,
        commands::{MeshDocVoxelize, MeshDocVoxelizeProfile},
    };
    use clap::Parser;
    use std::num::NonZeroU32;
    use voxsmith::{
        operations::mesh_doc::{VoxelScale, VoxelizeOptions},
        utilities::{FillMode, FlattenMode, GridResolution, ResolutionReference, VoxelFrame},
    };

    /// The options a `mesh-doc voxelize` invocation of the whitespace-separated
    /// `flags` resolves to over `profile`.
    fn resolve_over(flags: &str, profile: &MeshDocVoxelizeProfile) -> Result<VoxelizeOptions> {
        let argv = format!("voxelize model.glb {flags}");
        MeshDocVoxelize::try_parse_from(argv.split_whitespace())
            .unwrap()
            .resolve(profile)
    }

    /// The options `flags` resolve to with a valid resolution already set and
    /// no profile, so a test only supplies the flags it exercises.
    fn resolve(flags: &str) -> Result<VoxelizeOptions> {
        resolve_over(
            &format!("--resolution longest-world 32 {flags}"),
            &MeshDocVoxelizeProfile::default(),
        )
    }

    /// The profile `json` defines.
    fn profile(json: &str) -> MeshDocVoxelizeProfile {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn a_fill_color_is_rejected_on_a_sampled_surface() {
        assert!(
            resolve("--fill-mode surface --material-mode per-texel --fill-color #ff0000").is_err()
        );
    }

    #[test]
    fn a_flat_surface_accepts_a_fill_color() {
        assert!(resolve("--fill-mode surface --material-mode flat --fill-color #ff0000").is_ok());
    }

    #[test]
    fn a_solid_body_accepts_a_fill_color() {
        assert!(
            resolve("--fill-mode solid --material-mode per-texel --fill-color #ff0000").is_ok()
        );
    }

    #[test]
    fn a_sampled_surface_without_a_fill_color_is_fine() {
        assert!(resolve("--fill-mode surface --material-mode per-texel").is_ok());
    }

    #[test]
    fn a_world_reference_is_rejected_under_a_kept_scale() {
        assert!(resolve("--scale keep").is_err());
        assert!(resolve("").is_ok());

        let object = resolve_over(
            "--resolution longest-object 32 --scale keep",
            &MeshDocVoxelizeProfile::default(),
        );
        assert!(object.is_ok());
    }

    #[test]
    fn flattening_needs_the_world_frame_and_a_baked_scale() {
        assert_eq!(
            resolve("--flatten objects").unwrap().flatten,
            FlattenMode::Objects
        );
        assert_eq!(resolve("").unwrap().flatten, FlattenMode::None);

        for flags in ["--frame local", "--scale keep"] {
            let error = resolve_over(
                &format!("--voxel-size 0.5 --flatten nodes {flags}"),
                &MeshDocVoxelizeProfile::default(),
            )
            .unwrap_err()
            .to_string();
            assert!(
                error.contains("--flatten nodes needs --frame world and --scale bake"),
                "{error}"
            );
        }
    }

    #[test]
    fn neither_voxel_size_flag_defaults_to_one_meter_per_voxel() {
        let options = resolve_over("", &MeshDocVoxelizeProfile::default()).unwrap();
        assert_eq!(options.resolution, GridResolution::VoxelSize(1.0));
    }

    #[test]
    fn a_profile_fills_what_the_flags_leave_and_the_flags_win() {
        let local = profile(
            r##"{
                "resolution": {
                    "kind": "reference-count",
                    "reference": "longest-object",
                    "count": 16
                },
                "frame": "local",
                "fillColor": "#ff0000"
            }"##,
        );

        let options = resolve_over("", &local).unwrap();
        assert_eq!(
            options.resolution,
            GridResolution::ReferenceCount {
                reference: ResolutionReference::LongestObject,
                count: NonZeroU32::new(16).unwrap(),
            }
        );
        assert_eq!(options.frame, VoxelFrame::Local);
        assert_eq!(options.fill_color, Some([255, 0, 0, 255]));
        assert_eq!(options.fill_mode, FillMode::Solid);

        let options =
            resolve_over("--voxel-size 0.5 --frame world --fill-color none", &local).unwrap();
        assert_eq!(options.resolution, GridResolution::VoxelSize(0.5));
        assert_eq!(options.frame, VoxelFrame::World);
        assert_eq!(options.fill_color, None);
    }

    #[test]
    fn a_profile_combination_is_checked_like_the_flags() {
        let kept = profile(r#"{ "scale": "keep" }"#);
        assert!(resolve_over("--resolution world-x 8", &kept).is_err());

        let kept_world = profile(
            r#"{ "scale": "keep", "resolution": { "kind": "reference-count", "reference": "world-x", "count": 8 } }"#,
        );
        assert!(resolve_over("", &kept_world).is_err());
        assert_eq!(
            resolve_over("--scale bake", &kept_world).unwrap().scale,
            VoxelScale::Bake
        );
    }
}
