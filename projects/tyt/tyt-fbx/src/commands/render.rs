use crate::{
    CameraArgs, Dependencies, Error, Lighting, Projection, Renderer, Result, Script,
    embed_blender_script, select_object_names,
};
use clap::Parser;
use std::{
    env,
    ffi::OsString,
    io::{Error as IOError, ErrorKind},
    path::PathBuf,
};

/// The Blender script that renders an FBX file to an image.
const FBX_RENDER_PY: Script = embed_blender_script!("fbx_render.py");

/// Renders the meshes in an FBX file from a specified camera position. The
/// result is written to an image file, displayed inline in the terminal (Kitty,
/// iTerm2, Sixel, or ANSI fallback), or both.
#[derive(Clone, Debug, Parser)]
pub struct Render {
    /// The input FBX file.
    #[arg(value_name = "input-fbx")]
    input_fbx: PathBuf,

    /// The output PNG file to write. When omitted, the image is rendered to
    /// the terminal only.
    #[arg(value_name = "output-image", conflicts_with = "output_image_flag")]
    output_image_arg: Option<PathBuf>,

    /// The output PNG file to write. When omitted, the image is rendered to
    /// the terminal only.
    #[arg(
        value_name = "output-image",
        short = 'o',
        long = "output-image",
        conflicts_with = "output_image_arg"
    )]
    output_image_flag: Option<PathBuf>,

    /// Also displays the rendered image in the terminal. Implied when
    /// `output-image` is omitted.
    #[arg(value_name = "terminal", long)]
    terminal: bool,

    /// Render width in pixels.
    #[arg(value_name = "resolution-x", long, default_value_t = 1920)]
    resolution_x: u32,

    /// Render height in pixels.
    #[arg(value_name = "resolution-y", long, default_value_t = 1080)]
    resolution_y: u32,

    /// Camera focal length in millimeters. Cannot be combined with
    /// `--projection orthographic` or `--fov`.
    #[arg(value_name = "focal-length", long, conflicts_with = "fov")]
    focal_length: Option<f64>,

    /// Horizontal field of view in degrees. Cannot be combined with
    /// `--projection orthographic` or `--focal-length`.
    #[arg(value_name = "fov", long)]
    fov: Option<f64>,

    /// Camera projection.
    #[arg(
        value_name = "projection",
        long,
        value_enum,
        default_value_t = Projection::Perspective,
    )]
    projection: Projection,

    /// Orthographic scale (world units visible across the frame). Requires
    /// `--projection orthographic`. Defaults to the scene-bounds diagonal.
    #[arg(value_name = "ortho-scale", long)]
    ortho_scale: Option<f64>,

    /// Near clipping plane distance.
    #[arg(value_name = "near", long, default_value_t = 0.1)]
    near: f64,

    /// Far clipping plane distance.
    #[arg(value_name = "far", long, default_value_t = 1000.0)]
    far: f64,

    /// Render engine.
    #[arg(value_name = "renderer", long, value_enum, default_value_t = Renderer::Eevee)]
    renderer: Renderer,

    /// Render samples (AA or path-tracing samples, depending on the renderer).
    #[arg(value_name = "samples", long, default_value_t = 64)]
    samples: u32,

    /// Lighting preset.
    #[arg(
        value_name = "lighting",
        long,
        value_enum,
        default_value_t = Lighting::Environment,
    )]
    lighting: Lighting,

    #[command(flatten)]
    camera: CameraArgs,
}

impl Render {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        self.camera.validate()?;

        let misplaced_flag = match self.projection {
            Projection::Perspective if self.ortho_scale.is_some() => {
                Some("--ortho-scale is only valid with --projection orthographic")
            }

            Projection::Orthographic if self.focal_length.is_some() => {
                Some("--focal-length is only valid with --projection perspective")
            }

            Projection::Orthographic if self.fov.is_some() => {
                Some("--fov is only valid with --projection perspective")
            }

            _ => None,
        };
        if let Some(message) = misplaced_flag {
            return Err(Error::IO(IOError::new(ErrorKind::InvalidInput, message)));
        }

        let (lens_mode, lens_value) = match (self.focal_length, self.fov) {
            (_, Some(fov)) => ("fov", fov),
            (Some(focal), _) => ("focal", focal),
            (None, None) => ("focal", 50.0),
        };

        let subject_names = if self.camera.subject.is_empty() {
            Vec::new()
        } else {
            select_object_names(&dependencies, &self.input_fbx, &self.camera.subject)?
        };

        let output_image = self.output_image_arg.or(self.output_image_flag);
        let display_in_terminal = self.terminal || output_image.is_none();

        let (render_path, temp_dir) = match &output_image {
            Some(path) => {
                let absolute = if path.is_absolute() {
                    path.clone()
                } else {
                    env::current_dir()?.join(path)
                };
                (absolute, None)
            }

            None => {
                let dir = dependencies.create_temp_dir()?;
                (dir.join("render.png"), Some(dir))
            }
        };

        let result = (|| -> Result<()> {
            let mut args: Vec<OsString> = vec![
                self.input_fbx.clone().into_os_string(),
                render_path.clone().into_os_string(),
                self.resolution_x.to_string().into(),
                self.resolution_y.to_string().into(),
                self.projection.as_blender_type().into(),
                lens_mode.into(),
                lens_value.to_string().into(),
                self.ortho_scale.unwrap_or(0.0).to_string().into(),
                self.near.to_string().into(),
                self.far.to_string().into(),
                self.renderer.as_blender_engine().into(),
                self.samples.to_string().into(),
                self.lighting.as_blender_mode().into(),
            ];
            args.extend(self.camera.to_python_args(&subject_names));

            let stdout = dependencies.exec_temp_blender_script(&FBX_RENDER_PY, &args)?;

            if display_in_terminal {
                dependencies.display_image_in_terminal(&render_path)?;
            }

            self.camera.emit_print_camera(&dependencies, &stdout)?;

            Ok(())
        })();

        if let Some(dir) = temp_dir {
            let _ = dependencies.remove_dir_all(&dir);
        }

        result
    }
}
