use crate::{Dependencies, Error, Result};
use clap::Parser;
use std::path::{Path, PathBuf};

/// Separates a texture's red channel.
const RED: &[&str] = &["-channel", "R", "-separate", "+channel"];

/// Separates a combined texture's red channel, turning its alpha on first.
const RED_ALPHA_ON: &[&str] = &["-alpha", "on", "-channel", "R", "-separate", "+channel"];

/// Separates a texture's red channel, inverted.
const RED_INVERTED: &[&str] = &["-channel", "R", "-separate", "+channel", "-fx", "1-u"];

/// Extracts a texture's alpha channel.
const ALPHA: &[&str] = &["-alpha", "on", "-alpha", "extract"];

/// Extracts a texture's alpha channel, inverted except where it is 0.
const ALPHA_INVERTED: &[&str] = &["-alpha", "on", "-alpha", "extract", "-fx", "u==0 ? 0 : 1-u"];

/// Creates an MSE PNG from material texture maps, optionally copying the
/// albedo texture alongside.
///
/// The PNG packs metalness in R, smoothness (1 - roughness) in G, or roughness
/// under `--output-rough`, and emissive alpha in B.
///
/// By default, metalness and roughness are read from separate textures
/// (`*metalness.png` and `*roughness.png`). Pass `--combine-metal-rough` to
/// read both from a single legacy texture (R = metalness, A = roughness).
#[derive(Clone, Debug, Parser)]
pub struct CreateMse {
    /// Output base name. The output files are `<output-base>-mse.png` and
    /// `<output-base>-albedo.png`.
    #[arg(value_name = "output-base")]
    out_base: String,

    /// Search prefix for texture files. When set, searches for
    /// `<prefix>-metalness.png`, `<prefix>-roughness.png`,
    /// `<prefix>-emission.png`, and `<prefix>-albedo.png`.
    #[arg(value_name = "prefix", long)]
    prefix: Option<String>,

    /// Explicit path to the metalness texture. Cannot be combined with
    /// `--combine-metal-rough`.
    #[arg(value_name = "metal", long, conflicts_with = "combine_metal_rough")]
    metal: Option<PathBuf>,

    /// Explicit path to the roughness texture. Cannot be combined with
    /// `--combine-metal-rough`.
    #[arg(value_name = "rough", long, conflicts_with = "combine_metal_rough")]
    rough: Option<PathBuf>,

    /// Reads metalness and roughness from a single combined texture
    /// (legacy mode: R = metalness, A = roughness).
    #[arg(value_name = "combine-metal-rough", long)]
    combine_metal_rough: bool,

    /// Explicit path to the combined metalness-roughness texture. Requires
    /// `--combine-metal-rough`.
    #[arg(value_name = "metal-rough", long, requires = "combine_metal_rough")]
    metal_rough: Option<PathBuf>,

    /// Explicit path to the emissive texture.
    #[arg(value_name = "emissive", long)]
    emissive: Option<PathBuf>,

    /// Explicit path to the albedo texture.
    #[arg(value_name = "albedo", long)]
    albedo: Option<PathBuf>,

    /// Skips the metalness channel, leaving R black.
    #[arg(value_name = "ignore-metal", long)]
    ignore_metal: bool,

    /// Skips the roughness channel, leaving G black.
    #[arg(value_name = "ignore-rough", long)]
    ignore_rough: bool,

    /// Skips the emissive channel, leaving B black.
    #[arg(value_name = "ignore-emissive", long)]
    ignore_emissive: bool,

    /// Skips the albedo pass-through copy.
    #[arg(value_name = "ignore-albedo", long)]
    ignore_albedo: bool,

    /// Outputs roughness directly into the G channel instead of converting it
    /// to smoothness (1 - roughness).
    #[arg(value_name = "output-rough", long)]
    output_rough: bool,
}

impl CreateMse {
    /// Writes the MSE png, plus the albedo copy unless it is ignored.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        let CreateMse {
            out_base,
            prefix,
            metal,
            rough,
            combine_metal_rough,
            metal_rough,
            emissive,
            albedo,
            ignore_metal,
            ignore_rough,
            ignore_emissive,
            ignore_albedo,
            output_rough,
        } = self;

        // Resolves one texture: `None` when skipped, else the explicit path or the
        // single file matching `<prefix>-<name>.png` (`*<name>.png` without a prefix).
        let glob_prefix = prefix.map_or_else(|| "*".to_owned(), |prefix| format!("{prefix}-"));
        let resolve = |skip: bool, explicit: Option<PathBuf>, name: &str| -> Result<_> {
            if skip {
                return Ok(None);
            }
            Ok(Some(match explicit {
                Some(path) => coerce_png(path),
                None => dependencies.glob_single_match(&format!("{glob_prefix}{name}.png"))?,
            }))
        };
        let metal_rough_path = resolve(
            !combine_metal_rough || (ignore_metal && ignore_rough),
            metal_rough,
            "metalness",
        )?;
        let metal_path = resolve(combine_metal_rough || ignore_metal, metal, "metalness")?;
        let rough_path = resolve(combine_metal_rough || ignore_rough, rough, "roughness")?;
        let emissive_path = resolve(ignore_emissive, emissive, "emission")?;
        let albedo_path = resolve(ignore_albedo, albedo, "albedo")?;

        // ----------------------------------------------------------------
        // Determine base image for sizing
        // ----------------------------------------------------------------
        let base_img = metal_rough_path
            .as_ref()
            .or(metal_path.as_ref())
            .or(rough_path.as_ref())
            .or(emissive_path.as_ref())
            .or(albedo_path.as_ref())
            .ok_or_else(|| Error::Glob("all channels are ignored; nothing to do".into()))?;

        let size_output = dependencies.exec_magick([
            "identify".into(),
            "-ping".into(),
            "-format".into(),
            "%wx%h".into(),
            base_img.to_string_lossy().into_owned(),
        ])?;
        let size = String::from_utf8_lossy(&size_output).trim().to_string();
        if size.is_empty() {
            return Err(Error::Glob(format!(
                "couldn't determine image size for: {}",
                base_img.display()
            )));
        }

        // Each channel's source texture and the ops that pull the channel out of
        // it; a channel without a source stays black.
        let red = match (metal_rough_path.as_deref(), metal_path.as_deref()) {
            (Some(path), _) => Some((path, RED_ALPHA_ON)),
            (None, path) => path.map(|path| (path, RED)),
        };
        let green = match (
            metal_rough_path.as_deref(),
            rough_path.as_deref(),
            output_rough,
        ) {
            (Some(path), _, true) => Some((path, ALPHA)),
            (Some(path), _, false) => Some((path, ALPHA_INVERTED)),
            (None, Some(path), true) => Some((path, RED)),
            (None, Some(path), false) => Some((path, RED_INVERTED)),
            (None, None, _) => None,
        };
        let blue = emissive_path.as_deref().map(|path| (path, ALPHA));

        // ----------------------------------------------------------------
        // Create temp dir for intermediate channel PNGs
        // ----------------------------------------------------------------
        let tmpdir = dependencies.create_temp_dir()?;
        let result = create_mse_inner(
            &dependencies,
            [red, green, blue],
            albedo_path.as_deref(),
            &out_base,
            &size,
            &tmpdir,
        );
        dependencies.remove_dir_all(&tmpdir)?;
        result
    }
}

/// Writes each `(source, ops)` channel as a grayscale image sized to the base
/// image, combines them into the MSE png, and copies the albedo.
fn create_mse_inner(
    dependencies: &impl Dependencies,
    channels: [Option<(&Path, &[&str])>; 3],
    albedo_path: Option<&Path>,
    out_base: &str,
    size: &str,
    tmpdir: &Path,
) -> Result<()> {
    let resize = format!("{size}!");
    let images =
        ["r.png", "g.png", "b.png"].map(|name| tmpdir.join(name).to_string_lossy().into_owned());
    for (channel, image) in channels.into_iter().zip(&images) {
        match channel {
            Some((source, ops)) => {
                let source = source.to_string_lossy();
                let mut args = vec![&*source, "-colorspace", "sRGB"];
                args.extend(ops);
                args.extend(["-resize", &resize, image]);
                dependencies.exec_magick(args)?;
            }

            None => {
                dependencies.exec_magick(["-size", size, "xc:black", image])?;
            }
        }
    }

    // Combine R/G/B into MSE
    let mse_out = format!("{out_base}-mse.png");
    let [r, g, b] = &images;
    dependencies.exec_magick([r, g, b, "-combine", "-colorspace", "sRGB", &mse_out])?;

    dependencies.write_stdout(format!("Wrote: {mse_out}\n").as_bytes())?;

    // Copy albedo if not ignored
    if let Some(albedo) = albedo_path {
        let albedo_out = format!("{out_base}-albedo.png");
        dependencies.copy_file(albedo, &albedo_out)?;
        dependencies.write_stdout(format!("Wrote: {albedo_out}\n").as_bytes())?;
    }

    Ok(())
}

/// If the path has no extension, assume `.png`.
fn coerce_png(p: PathBuf) -> PathBuf {
    if p.extension().is_none() {
        p.with_extension("png")
    } else {
        p
    }
}
