use crate::{
    Dependencies, Error, MeshInput, MeshRequest, Model, ModelType, OutputMode, Result,
    TargetFormat, TextureQuality, Topology, WaitArgs, parent_dir, relative, track_task,
    with_suffix,
};
use clap::{ArgAction, ArgGroup, Parser, value_parser};
use std::path::PathBuf;

/// Generates a 3D mesh from an image using Meshy's Image to 3D API.
///
/// On a successful create, writes `<output-base>.meshy.mesh.json` and prints the
/// task id. With `--wait`, blocks until the task completes and downloads its
/// result files; otherwise fetch them later with `poll`.
///
/// See https://docs.meshy.ai/en/api/image-to-3d.
#[derive(Clone, Debug, Parser)]
#[command(
    name = "mesh",
    group(
        ArgGroup::new("texture_style")
            .args(["texture_prompt", "texture_prompt_file", "texture_image"])
    )
)]
pub struct Mesh {
    /// The input image, relative to the current directory.
    #[arg(value_name = "image")]
    image: PathBuf,

    /// Base path prefixing every output file (e.g. `<output-base>.usdz`),
    /// relative to the current directory. Defaults to the image's base name.
    #[arg(value_name = "output-base")]
    output_base: Option<PathBuf>,

    /// The generation pipeline. `lowpoly` cannot be combined with `--model` or
    /// the remesh options.
    #[arg(value_name = "model-type", long = "model-type", value_enum, default_value_t = ModelType::Standard)]
    model_type: ModelType,

    /// The model to use. Cannot be combined with `--model-type lowpoly`.
    #[arg(value_name = "model", long, value_enum)]
    model: Option<Model>,

    /// Textures the model. `--texture=false` skips texturing.
    #[arg(
        value_name = "texture",
        long,
        action = ArgAction::Set,
        num_args = 0..=1,
        require_equals = true,
        default_value_t = true,
        default_missing_value = "true",
    )]
    texture: bool,

    /// Generates PBR maps (metallic, roughness, normal) alongside the base
    /// color. Requires `--texture`.
    #[arg(
        value_name = "texture-gen-pbr",
        long = "texture-gen-pbr",
        action = ArgAction::Set,
        num_args = 0..=1,
        require_equals = true,
        default_missing_value = "true",
    )]
    texture_gen_pbr: Option<bool>,

    /// The base color texture quality. Requires `--texture`.
    #[arg(value_name = "texture-quality", long = "texture-quality", value_enum)]
    texture_quality: Option<TextureQuality>,

    /// A text prompt guiding texturing (max 600 characters). Requires
    /// `--texture`.
    #[arg(value_name = "texture-prompt", long = "texture-prompt")]
    texture_prompt: Option<String>,

    /// A file holding the texturing prompt, relative to the current directory
    /// (max 600 characters). Requires `--texture`.
    #[arg(value_name = "texture-prompt-file", long = "texture-prompt-file")]
    texture_prompt_file: Option<PathBuf>,

    /// An image guiding texturing, relative to the current directory. Requires
    /// `--texture`.
    #[arg(value_name = "texture-image", long = "texture-image")]
    texture_image: Option<PathBuf>,

    /// Runs the remesh phase. Cannot be combined with `--model-type lowpoly`.
    #[arg(
        value_name = "remesh",
        long,
        action = ArgAction::Set,
        num_args = 0..=1,
        require_equals = true,
        default_missing_value = "true",
    )]
    remesh: Option<bool>,

    /// The topology of the generated model. Requires `--remesh`.
    #[arg(value_name = "topology", long, value_enum)]
    topology: Option<Topology>,

    /// The target polygon count (100-300000). Requires `--remesh`. Cannot be
    /// combined with `--decimation-mode`.
    #[arg(
        value_name = "target-polycount",
        long = "target-polycount",
        value_parser = value_parser!(u32).range(100..=300_000),
        conflicts_with = "decimation_mode",
    )]
    target_polycount: Option<u32>,

    /// Adaptive decimation level: `1` ultra, `2` high, `3` medium, `4` low.
    /// Requires `--remesh`. Cannot be combined with `--target-polycount`.
    #[arg(value_name = "decimation-mode", long = "decimation-mode", value_parser = value_parser!(u8).range(1..=4))]
    decimation_mode: Option<u8>,

    /// Also saves the glTF binary (`.glb`) captured before the remesh phase.
    /// Requires `--remesh`.
    #[arg(
        value_name = "save-pre-remeshed-model",
        long = "save-pre-remeshed-model",
        action = ArgAction::Set,
        num_args = 0..=1,
        require_equals = true,
        default_missing_value = "true",
    )]
    save_pre_remeshed_model: Option<bool>,

    /// Optimizes the input image for better results. Only supported on Meshy 6,
    /// where it defaults to `true`.
    #[arg(
        value_name = "image-enhancement",
        long = "image-enhancement",
        action = ArgAction::Set,
        num_args = 0..=1,
        require_equals = true,
        default_missing_value = "true",
    )]
    image_enhancement: Option<bool>,

    /// Keeps the input's highlights and shadows baked into the base color
    /// texture. Only supported on Meshy 6, where it defaults to `false`.
    #[arg(
        value_name = "keep-lighting",
        long = "keep-lighting",
        action = ArgAction::Set,
        num_args = 0..=1,
        require_equals = true,
        default_missing_value = "true",
    )]
    keep_lighting: Option<bool>,

    /// A 3D file format to generate. Defaults to `usdz`. Repeatable.
    #[arg(value_name = "target-format", long = "target-format", value_enum)]
    target_format: Vec<TargetFormat>,

    /// Renders the four cardinal-view thumbnails (front, right, back, left)
    /// instead of just one. Adds roughly three seconds of latency.
    #[arg(
        value_name = "multi-view-thumbnails",
        long = "multi-view-thumbnails",
        action = ArgAction::Set,
        num_args = 0..=1,
        require_equals = true,
        default_value_t = true,
        default_missing_value = "true",
    )]
    multi_view_thumbnails: bool,

    /// How much to print.
    #[arg(value_name = "output", long, value_enum, default_value_t = OutputMode::AllThumbnails)]
    output: OutputMode,

    #[command(flatten)]
    wait: WaitArgs,
}

impl Mesh {
    /// Creates the image-to-3D task and writes its task file.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        let lowpoly = self.model_type == ModelType::Lowpoly;

        // Lowpoly ignores the model and remesh options, so reject them outright.
        if lowpoly {
            for (set, flag) in [
                (self.model.is_some(), "--model"),
                (self.topology.is_some(), "--topology"),
                (self.target_polycount.is_some(), "--target-polycount"),
                (self.decimation_mode.is_some(), "--decimation-mode"),
                (self.remesh.is_some(), "--remesh"),
                (
                    self.save_pre_remeshed_model.is_some(),
                    "--save-pre-remeshed-model",
                ),
            ] {
                if set {
                    return Err(Error::LowpolyConflict(flag));
                }
            }
        }

        // Lowpoly is always Meshy 6, so its Meshy 6-only options still apply.
        let model = if lowpoly {
            None
        } else {
            Some(self.model.unwrap_or(Model::Meshy6))
        };
        let is_meshy6 = model.map(Model::is_meshy6).unwrap_or(true);

        // Texturing options require --texture.
        if !self.texture {
            for (set, flag) in [
                (self.texture_gen_pbr.is_some(), "--texture-gen-pbr"),
                (self.texture_quality.is_some(), "--texture-quality"),
                (self.texture_prompt.is_some(), "--texture-prompt"),
                (self.texture_prompt_file.is_some(), "--texture-prompt-file"),
                (self.texture_image.is_some(), "--texture-image"),
            ] {
                if set {
                    return Err(Error::TextureOptionWithoutTexture(flag));
                }
            }
        }

        // Remesh options require --remesh (lowpoly is already rejected above).
        let remesh_on = !lowpoly && self.remesh.unwrap_or(true);
        if !remesh_on {
            for (set, flag) in [
                (self.topology.is_some(), "--topology"),
                (self.target_polycount.is_some(), "--target-polycount"),
                (self.decimation_mode.is_some(), "--decimation-mode"),
                (
                    self.save_pre_remeshed_model.is_some(),
                    "--save-pre-remeshed-model",
                ),
            ] {
                if set {
                    return Err(Error::RemeshOptionWithoutRemesh(flag));
                }
            }
        }

        // image_enhancement and keep_lighting require Meshy 6.
        if !is_meshy6 {
            if self.image_enhancement.is_some() {
                return Err(Error::Meshy6Only("--image-enhancement"));
            }
            if self.keep_lighting.is_some() {
                return Err(Error::Meshy6Only("--keep-lighting"));
            }
        }

        // Paths are anchored to the cwd but stored relative to the task file so
        // the file and its outputs travel together.
        let cwd = dependencies.current_dir()?;
        let image_abs = cwd.join(&self.image);
        let output_base = self.output_base.unwrap_or_else(|| {
            PathBuf::from(self.image.file_stem().unwrap_or(self.image.as_os_str()))
        });
        let output_base_abs = cwd.join(output_base);
        let json_path = with_suffix(&output_base_abs, ".meshy.mesh.json");
        let json_dir = parent_dir(&json_path);
        let image_rel = relative(&json_dir, &image_abs);

        let texture_image_abs = self.texture_image.map(|path| cwd.join(path));
        let texture_image_rel = texture_image_abs
            .as_ref()
            .map(|path| relative(&json_dir, path));

        // Texture phase fields, present only when texturing.
        let (enable_pbr, hd_texture, texture_prompt) = if self.texture {
            let quality = self.texture_quality.unwrap_or(TextureQuality::Normal);
            if quality.is_hd() && !is_meshy6 {
                return Err(Error::Meshy6Only("--texture-quality hd"));
            }
            let prompt = match (self.texture_prompt, self.texture_prompt_file) {
                (Some(prompt), _) => Some(prompt),
                (None, Some(file)) => Some(dependencies.read_text(&cwd.join(file))?),
                (None, None) => None,
            };
            if let Some(prompt) = &prompt {
                let length = prompt.chars().count();
                if length > 600 {
                    return Err(Error::TexturePromptTooLong(length));
                }
            }
            (
                Some(self.texture_gen_pbr.unwrap_or(true)),
                Some(quality.is_hd()),
                prompt,
            )
        } else {
            (None, None, None)
        };

        // Remesh phase fields, present only when remeshing.
        let (topology, target_polycount, save_pre_remeshed_model) = if remesh_on {
            let topology = self
                .topology
                .unwrap_or(Topology::Triangle)
                .as_api_str()
                .to_owned();
            // The default polycount is dropped when a decimation mode is set.
            let polycount = if self.decimation_mode.is_some() {
                None
            } else {
                Some(self.target_polycount.unwrap_or(30000))
            };
            (
                Some(topology),
                polycount,
                Some(self.save_pre_remeshed_model.unwrap_or(false)),
            )
        } else {
            (None, None, None)
        };

        // Meshy 6-only fields. `--keep-lighting` is the inverse of the API's
        // `remove_lighting`.
        let (image_enhancement, remove_lighting) = if is_meshy6 {
            (
                Some(self.image_enhancement.unwrap_or(true)),
                Some(!self.keep_lighting.unwrap_or(false)),
            )
        } else {
            (None, None)
        };

        let input = MeshInput {
            image: image_rel,
            model_type: self.model_type.as_api_str().to_owned(),
            ai_model: model.map(|model| model.as_api_str().to_owned()),
            should_texture: self.texture,
            enable_pbr,
            hd_texture,
            texture_prompt,
            texture_image: texture_image_rel,
            should_remesh: if lowpoly { None } else { Some(remesh_on) },
            topology,
            target_polycount,
            decimation_mode: self.decimation_mode,
            save_pre_remeshed_model,
            image_enhancement,
            remove_lighting,
            target_formats: TargetFormat::api_strs(&self.target_format),
            pose_mode: String::new(),
            moderation: false,
            auto_size: false,
            multi_view_thumbnails: self.multi_view_thumbnails,
        };

        let api_key = dependencies.meshy_api_key()?;

        let request = MeshRequest {
            input,
            image_path: image_abs,
            texture_image_path: texture_image_abs,
        };
        let head = dependencies.create_task(&api_key, &request)?;
        track_task(
            &dependencies,
            &api_key,
            &head,
            &json_path,
            &output_base_abs,
            self.output,
            &self.wait,
        )
    }
}
