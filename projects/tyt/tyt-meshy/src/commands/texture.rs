use crate::{
    Dependencies, Error, Model, OutputMode, Result, TargetFormat, TextureInput, TextureQuality,
    TextureRequest, WaitArgs, parent_dir, relative, track_task, with_suffix,
};
use clap::{ArgAction, ArgGroup, Parser};
use std::path::{Path, PathBuf};

/// Retextures an existing Meshy mesh using Meshy's Retexture API.
///
/// Reads a `<output-base>.meshy.mesh.json` written by `mesh` and sends
/// its `taskId` as the retexture `input_task_id`. A texture style is required:
/// exactly one of `--texture-prompt`, `--texture-prompt-file`, or
/// `--texture-image`. Writes `<output-base>.meshy.texture.json` and prints the
/// task id. With `--wait`, blocks until the task completes and downloads its
/// result files; otherwise fetch them later with `poll`.
///
/// See https://docs.meshy.ai/en/api/retexture.
#[derive(Clone, Debug, Parser)]
#[command(
    name = "texture",
    group(
        ArgGroup::new("texture_style")
            .args(["texture_prompt", "texture_prompt_file", "texture_image"])
    )
)]
pub struct Texture {
    /// The input `<output-base>.meshy.mesh.json` file, relative to the current
    /// directory. Its `taskId` is sent as `input_task_id`.
    #[arg(value_name = "meshy-mesh-json")]
    meshy_mesh_json_path: PathBuf,

    /// A text prompt guiding texturing (max 600 characters).
    #[arg(value_name = "texture-prompt", long = "texture-prompt")]
    texture_prompt: Option<String>,

    /// A file holding the texturing prompt, relative to the current directory
    /// (max 600 characters).
    #[arg(value_name = "texture-prompt-file", long = "texture-prompt-file")]
    texture_prompt_file: Option<PathBuf>,

    /// An image guiding texturing, relative to the current directory.
    #[arg(value_name = "texture-image", long = "texture-image")]
    texture_image: Option<PathBuf>,

    /// The model to use for retexturing.
    #[arg(value_name = "model", long, value_enum, default_value_t = Model::Meshy6)]
    model: Model,

    /// Generates PBR maps (metallic, roughness, normal) alongside the base color.
    #[arg(
        value_name = "texture-gen-pbr",
        long = "texture-gen-pbr",
        action = ArgAction::Set,
        num_args = 0..=1,
        require_equals = true,
        default_value_t = true,
        default_missing_value = "true",
    )]
    texture_gen_pbr: bool,

    /// The base color texture quality.
    #[arg(value_name = "texture-quality", long = "texture-quality", value_enum, default_value_t = TextureQuality::Normal)]
    texture_quality: TextureQuality,

    /// Reuses the source model's original UVs instead of generating new ones.
    #[arg(
        value_name = "original-uv",
        long = "original-uv",
        action = ArgAction::Set,
        num_args = 0..=1,
        require_equals = true,
        default_value_t = false,
        default_missing_value = "true",
    )]
    original_uv: bool,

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

    /// How much to print.
    #[arg(value_name = "output", long, value_enum, default_value_t = OutputMode::AllThumbnails)]
    output: OutputMode,

    #[command(flatten)]
    wait: WaitArgs,
}

impl Texture {
    /// Creates the retexture task and writes its task file.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        let is_meshy6 = self.model.is_meshy6();

        // Exactly one texture style is required; clap rejects more than one.
        if self.texture_prompt.is_none()
            && self.texture_prompt_file.is_none()
            && self.texture_image.is_none()
        {
            return Err(Error::TextureStyleRequired);
        }

        // hd quality and keep-lighting require Meshy 6.
        if self.texture_quality.is_hd() && !is_meshy6 {
            return Err(Error::Meshy6Only("--texture-quality hd"));
        }
        if !is_meshy6 && self.keep_lighting.is_some() {
            return Err(Error::Meshy6Only("--keep-lighting"));
        }

        // The output base is the source path with its `.meshy.mesh.json` suffix
        // stripped; outputs are written alongside it.
        let cwd = dependencies.current_dir()?;
        let input_json_path = cwd.join(self.meshy_mesh_json_path);
        let output_base_abs = strip_mesh_suffix(&input_json_path);
        let json_path = with_suffix(&output_base_abs, ".meshy.texture.json");
        let json_dir = parent_dir(&json_path);

        let input_task_id = dependencies.read_input_task_id(&input_json_path)?;

        // The texture style is either a text prompt or a local style image.
        let text_style_prompt = match (self.texture_prompt, self.texture_prompt_file) {
            (Some(prompt), _) => Some(prompt),
            (None, Some(file)) => Some(dependencies.read_text(&cwd.join(file))?),
            (None, None) => None,
        };
        if let Some(prompt) = &text_style_prompt {
            let length = prompt.chars().count();
            if length > 600 {
                return Err(Error::TexturePromptTooLong(length));
            }
        }

        let style_image_abs = self.texture_image.map(|path| cwd.join(path));
        let image_style_url = style_image_abs
            .as_ref()
            .map(|path| relative(&json_dir, path));

        let input = TextureInput {
            input_task_id,
            text_style_prompt,
            image_style_url,
            ai_model: self.model.as_api_str().to_owned(),
            enable_pbr: self.texture_gen_pbr,
            hd_texture: self.texture_quality.is_hd(),
            enable_original_uv: self.original_uv,
            // `--keep-lighting` is the inverse of the API's `remove_lighting`.
            remove_lighting: is_meshy6.then(|| !self.keep_lighting.unwrap_or(false)),
            target_formats: TargetFormat::api_strs(&self.target_format),
            moderation: false,
        };

        let api_key = dependencies.meshy_api_key()?;

        let request = TextureRequest {
            input,
            image_style_path: style_image_abs,
        };
        let head = dependencies.create_texture_task(&api_key, &request)?;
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

/// Strips a trailing `.meshy.mesh.json` from `path`, falling back to dropping a
/// single extension when the suffix is absent.
fn strip_mesh_suffix(path: &Path) -> PathBuf {
    match path
        .to_str()
        .and_then(|s| s.strip_suffix(".meshy.mesh.json"))
    {
        Some(stripped) => PathBuf::from(stripped),
        None => path.with_extension(""),
    }
}
