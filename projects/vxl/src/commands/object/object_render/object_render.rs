use crate::{
    CliValue, Dependencies, Error, Mp4Writer, ObjectSelection, PositiveF64, ReadFile, Result,
    VoxelInput, WriteFile, cli_value_parser,
    commands::{
        BloomEntry, DEFAULT_BORDER_COLOR, DEFAULT_BORDER_WIDTH, FieldOfView, FilmstripFrames,
        ImageKind, ImageRecord, ImageTable, LightKind, LightTable, NonNegativeF64, OutputKind,
        PlayFps, PoseEntry, Posing, ProjectionKind, RenderProfile, RenderProfileStack, SrgbColor,
        StillSeconds, TransformFrame, UnitQuaternion, ViewTable, load_background_record,
        load_render_profile_set,
    },
    flag_occurrences, flag_or_profile, parse_flag_index, parse_flag_value,
};
use branded_id::{IdVec, IteratorExt, U32Id};
use clap::{ArgAction, Parser};
use sky_json::{SkyColor, SkyEntry, choose_sky};
use std::{
    borrow::Cow,
    collections::{BTreeMap, HashMap},
    fmt::Display,
    io::ErrorKind,
    num::NonZeroU32,
    path::{Path, PathBuf},
    result::Result as StdResult,
    slice,
    str::FromStr,
};
use ty_math::{TyAngleUnit, TyAxis3, TyQuaternionF64, TySrgbaU8, TyVector3F64};
use ty_preferences::ProfileSet;
use voxcore::{VoxExt, VoxMain};
use voxsmith::{
    Error as VoxsmithError,
    dependencies::DependenciesImpl as VoxsmithDependenciesImpl,
    operations::{
        node::rotate_nodes,
        object::{
            BRenderView, FitOrFixed, LightRecord, PoseRenderer, PoseTransform, RenderBloom,
            RenderOcclusion, RenderOutput, RenderRecord, RenderReflections, RenderShadow,
            RenderView, RenderedView, Rotation, ViewRecord, encode_render_png, render,
        },
    },
    utilities::select_nodes,
};

/// Renders the selected objects, placed by the hierarchy reaching them, under
/// the views and lights the profiles and flags set, into the images they set,
/// to the terminal, a PNG per image, or an MP4 per image. A run that sets no
/// view and no image renders the built-in `hero` view, and one that sets no rig
/// uses the built-in `studio` rig. The model renders at rest unless a pose flag
/// or a profile's `pose` poses it.
#[derive(Clone, Debug, Parser)]
#[command(name = "render")]
pub struct ObjectRender {
    #[command(flatten)]
    input: VoxelInput,

    /// Where the images go. In the terminal the images show one below another,
    /// each scaled to fit, through the Kitty or iTerm2 graphics protocol or as
    /// ANSI half blocks. As PNG, the only image, or else the only sheet among
    /// several images, writes the stem with `.png` beside the input, and every
    /// other image adds a hyphen and its name to the stem. As MP4, each image
    /// plays the run's play pose into an H.264 MP4 under the same names, which
    /// `ffmpeg` encodes. An MP4 takes a play pose. Each file's path prints on
    /// its own line. Defaults to `terminal`.
    #[arg(value_name = "to", long, value_parser = cli_value_parser::<OutputKind>())]
    to: Option<OutputKind>,

    /// The stem of the PNGs or MP4s the run writes. Defaults to the input's,
    /// which a posed run follows with a hyphen and the clip's name, and a
    /// still with another hyphen and its time, such as `robot-wave` or
    /// `robot-wave-0.15`. Errors under the terminal.
    #[arg(value_name = "file-stem", long)]
    file_stem: Option<String>,

    /// The image width in pixels. Defaults to `1024`.
    #[arg(value_name = "width", long)]
    width: Option<NonZeroU32>,

    /// The image height in pixels. Defaults to `1024`.
    #[arg(value_name = "height", long)]
    height: Option<NonZeroU32>,

    /// The sky behind the scene in the JSON a profile's `sky` takes: a sky
    /// of a file, `{"kind": "file", "path": ..., "key": ...}`, or one
    /// written in place, `{"kind": "embedded", "value": ...}`. Without a
    /// sky, white fills the pixels no ray hits.
    #[arg(
        value_name = "sky",
        long,
        value_parser = parse_sky,
        conflicts_with_all = ["sky_file", "sky_key", "sky_background"]
    )]
    sky: Option<SkyEntry>,

    /// The `*.sky.json` holding the sky `--sky-key` picks.
    #[arg(value_name = "sky-file", long)]
    sky_file: Option<PathBuf>,

    /// The key of the sky in `--sky-file`.
    #[arg(value_name = "sky-key", long)]
    sky_key: Option<String>,

    /// A sky of one color written in place, as `#RRGGBB` or `#RRGGBBAA`.
    /// The image keeps its alpha where no ray hits.
    #[arg(
        value_name = "sky-background",
        long,
        conflicts_with_all = ["sky_file", "sky_key"]
    )]
    sky_background: Option<SkyColor>,

    /// What the reflections read. `sky` errors in a run with no sky. Defaults
    /// to the sky when the run sets one, else the rig's hemisphere lights.
    #[arg(
        value_name = "reflections",
        long,
        value_parser = cli_value_parser::<RenderReflections>()
    )]
    reflections: Option<RenderReflections>,

    /// The occlusion the render shades with. Defaults to `corner`.
    #[arg(value_name = "occlusion", long, value_parser = cli_value_parser::<RenderOcclusion>())]
    occlusion: Option<RenderOcclusion>,

    /// A uniform scale on the document's meters. A point or spot light's
    /// falloff runs in meters after it applies. Defaults to `1.0`.
    #[arg(value_name = "scene-scale", long)]
    scene_scale: Option<PositiveF64>,

    /// The factor scaling the bloom halo over the emissive term, zero or more,
    /// where `0` skips the pass. Turns the bloom on. Defaults to the profile's
    /// strength, else `1`.
    #[arg(value_name = "strength", long)]
    bloom_strength: Option<NonNegativeF64>,

    /// The bloom halo's reach as a fraction of the shorter image side,
    /// greater than zero. Turns the bloom on. Defaults to the profile's
    /// radius, else `0.03`.
    #[arg(value_name = "fraction", long)]
    bloom_radius: Option<PositiveF64>,

    /// The level in linear light an emission's brightest channel must exceed
    /// to bloom, zero or more. Turns the bloom on. Defaults to the profile's
    /// threshold, else `1`, which keeps a material at glTF's default emissive
    /// strength from blooming.
    #[arg(value_name = "threshold", long)]
    bloom_threshold: Option<NonNegativeF64>,

    /// Applies a profile with its bases and imports. A flag replaces the
    /// element it collides with. Repeatable: the views and images merge by
    /// name, the lights merge as one rig, and an element two profiles set
    /// errors unless one imports the other. The profiles come from the
    /// built-ins and each `.vxlconfig`'s `object.render.profiles`, and `vxl
    /// profile object render list` lists them.
    #[arg(value_name = "profile", long, action = ArgAction::Append)]
    profile: Vec<String>,

    /// Applies a profile's views alone, with the views its bases and
    /// `viewsFrom` imports bring. Repeatable.
    #[arg(value_name = "profile", long, action = ArgAction::Append)]
    views_from: Vec<String>,

    /// Applies a profile's images alone, with the images its bases and
    /// `imagesFrom` imports bring. Repeatable.
    #[arg(value_name = "profile", long, action = ArgAction::Append)]
    images_from: Vec<String>,

    /// Applies a profile's light rig alone, with the rig its bases and
    /// `lightsFrom` imports bring. Repeatable.
    #[arg(value_name = "profile", long, action = ArgAction::Append)]
    lights_from: Vec<String>,

    /// The frame the named view's `--view-position` and rotation are read
    /// in: `world`, `subject`, or `node`. Repeatable.
    #[arg(
        value_names = ["view", "frame"],
        long,
        num_args = 2,
        action = ArgAction::Append,
    )]
    view_frame: Vec<String>,

    /// The node path the named view's `node` frame reads its position and
    /// rotation in: a gitignore-style hierarchy-path pattern that matches
    /// exactly one node. Repeatable.
    #[arg(
        value_names = ["view", "path"],
        long,
        num_args = 2,
        action = ArgAction::Append,
    )]
    view_node: Vec<String>,

    /// The named view's position in its frame, in meters. Repeatable.
    #[arg(
        value_names = ["view", "x", "y", "z"],
        long,
        num_args = 4,
        allow_negative_numbers = true,
        action = ArgAction::Append,
    )]
    view_position: Vec<String>,

    /// The named view's rotation as a unit quaternion. Repeatable.
    #[arg(
        value_names = ["view", "x", "y", "z", "w"],
        long,
        num_args = 5,
        allow_negative_numbers = true,
        action = ArgAction::Append,
    )]
    view_quaternion: Vec<String>,

    /// The named view's rotation as Euler angles in degrees about the fixed
    /// x, y, then z axes. Repeatable.
    #[arg(
        value_names = ["view", "x", "y", "z"],
        long,
        num_args = 4,
        allow_negative_numbers = true,
        action = ArgAction::Append,
    )]
    view_euler: Vec<String>,

    /// Aims the named view's -Z at a point in its frame, with its frame's +Y
    /// up. Beside `--view-orbit`, the point sets the orbit's center in world
    /// space, and the orbit takes its distance in meters. Repeatable.
    #[arg(
        value_names = ["view", "x", "y", "z"],
        long,
        num_args = 4,
        allow_negative_numbers = true,
        action = ArgAction::Append,
    )]
    view_look_at: Vec<String>,

    /// The named view's rotation as the one facing its frame's origin from
    /// the direction at an azimuth from +Z toward +X and an elevation toward
    /// +Y, in degrees. Repeatable.
    #[arg(
        value_names = ["view", "azimuth", "elevation"],
        long,
        num_args = 3,
        allow_negative_numbers = true,
        action = ArgAction::Append,
    )]
    view_angles: Vec<String>,

    /// Places the named view on a sphere about the subject's center or the
    /// `--view-look-at` point, facing it, at an azimuth and elevation in
    /// degrees and a distance in meters or `fit`. Replaces the frame,
    /// position, and rotation. Repeatable.
    #[arg(
        value_names = ["view", "azimuth", "elevation", "distance"],
        long,
        num_args = 4,
        allow_negative_numbers = true,
        action = ArgAction::Append,
    )]
    view_orbit: Vec<String>,

    /// The named view's projection, `perspective` or `orthographic`. Defaults
    /// to `perspective`. A kind other than the profile's drops the profile's
    /// fov or scale for the view. Repeatable.
    #[arg(
        value_names = ["view", "projection"],
        long,
        num_args = 2,
        action = ArgAction::Append,
    )]
    view_projection: Vec<String>,

    /// The named view's vertical field of view in degrees under
    /// `perspective`. Defaults to `35`. Errors under `orthographic`.
    /// Repeatable.
    #[arg(
        value_names = ["view", "degrees"],
        long,
        num_args = 2,
        action = ArgAction::Append,
    )]
    view_fov: Vec<String>,

    /// The world units across the shorter image side under `orthographic`,
    /// or `fit`. Defaults to `fit`. Errors under `perspective`. Repeatable.
    #[arg(
        value_names = ["view", "scale"],
        long,
        num_args = 2,
        action = ArgAction::Append,
    )]
    view_scale: Vec<String>,

    /// Narrows the named view's subject, which its `subject` frame and orbit
    /// are about, to the rendered objects a gitignore-style hierarchy-path
    /// pattern matches. Repeatable; unions the patterns.
    #[arg(
        value_names = ["view", "select"],
        long,
        num_args = 2,
        action = ArgAction::Append,
    )]
    view_select: Vec<String>,

    /// Declares the named image. Every `--image*` flag names its image, and
    /// the first mention creates the image. The name suffixes the file.
    /// Repeatable.
    #[arg(value_name = "image", long, action = ArgAction::Append)]
    image: Vec<String>,

    /// The named image's kind, `view` or `sheet`. Defaults to `view`. A kind
    /// other than the profile's drops the profile's view, views, and borders
    /// for the image. Repeatable.
    #[arg(
        value_names = ["image", "kind"],
        long,
        num_args = 2,
        action = ArgAction::Append,
    )]
    image_kind: Vec<String>,

    /// The view the named `view` image draws. Defaults to the image's name.
    /// Errors on a `sheet`. Repeatable.
    #[arg(
        value_names = ["image", "view"],
        long,
        num_args = 2,
        action = ArgAction::Append,
    )]
    image_view: Vec<String>,

    /// Adds a view to the named sheet's tiles in order. Errors on a `view`
    /// image. Repeatable; the flags replace a profile's list whole.
    #[arg(
        value_names = ["image", "view"],
        long,
        num_args = 2,
        action = ArgAction::Append,
    )]
    image_views: Vec<String>,

    /// The width in pixels of the border between the named sheet's tiles.
    /// Defaults to `8`. Errors on a `view` image. Repeatable.
    #[arg(
        value_names = ["image", "pixels"],
        long,
        num_args = 2,
        action = ArgAction::Append,
    )]
    image_border_width: Vec<String>,

    /// The color of the border between the named sheet's tiles as a
    /// `#RRGGBB` hex color. Defaults to `#808080`. Errors on a `view` image.
    /// Repeatable.
    #[arg(
        value_names = ["image", "color"],
        long,
        num_args = 2,
        action = ArgAction::Append,
    )]
    image_border_color: Vec<String>,

    /// Declares the indexed light's kind, `directional`, `point`, `spot`, or
    /// `hemisphere`. Lights number from `0` with no gaps. Any `--light`
    /// replaces a profile's rig whole. Repeatable.
    #[arg(
        value_names = ["light-index", "kind"],
        long,
        num_args = 2,
        action = ArgAction::Append,
    )]
    light: Vec<String>,

    /// The frame the indexed light's transform is read in: `world`,
    /// `camera`, or `node` for a directional light, and `world`, `subject`,
    /// `camera`, or `node` for a point or spot light. Repeatable.
    #[arg(
        value_names = ["light-index", "frame"],
        long,
        num_args = 2,
        action = ArgAction::Append,
    )]
    light_frame: Vec<String>,

    /// The node path the indexed light's `node` frame reads its transform
    /// in: a gitignore-style hierarchy-path pattern that matches exactly one
    /// node. Repeatable.
    #[arg(
        value_names = ["light-index", "path"],
        long,
        num_args = 2,
        action = ArgAction::Append,
    )]
    light_node: Vec<String>,

    /// The indexed point or spot light's position in its frame, in meters.
    /// Repeatable.
    #[arg(
        value_names = ["light-index", "x", "y", "z"],
        long,
        num_args = 4,
        allow_negative_numbers = true,
        action = ArgAction::Append,
    )]
    light_position: Vec<String>,

    /// The indexed directional or spot light's rotation as a unit
    /// quaternion. Repeatable.
    #[arg(
        value_names = ["light-index", "x", "y", "z", "w"],
        long,
        num_args = 5,
        allow_negative_numbers = true,
        action = ArgAction::Append,
    )]
    light_quaternion: Vec<String>,

    /// The indexed directional or spot light's rotation as Euler angles in
    /// degrees about the fixed x, y, then z axes. Repeatable.
    #[arg(
        value_names = ["light-index", "x", "y", "z"],
        long,
        num_args = 4,
        allow_negative_numbers = true,
        action = ArgAction::Append,
    )]
    light_euler: Vec<String>,

    /// Aims the indexed directional or spot light's -Z at a point in its
    /// frame. A directional light aims from the frame's origin. Repeatable.
    #[arg(
        value_names = ["light-index", "x", "y", "z"],
        long,
        num_args = 4,
        allow_negative_numbers = true,
        action = ArgAction::Append,
    )]
    light_look_at: Vec<String>,

    /// The direction the indexed directional or spot light shines from, as
    /// an azimuth from +Z toward +X and an elevation toward +Y, in degrees.
    /// Repeatable.
    #[arg(
        value_names = ["light-index", "azimuth", "elevation"],
        long,
        num_args = 3,
        allow_negative_numbers = true,
        action = ArgAction::Append,
    )]
    light_angles: Vec<String>,

    /// Places the indexed point or spot light on a sphere about the
    /// subject's center at an azimuth and elevation in degrees and a
    /// distance in meters. A spot faces the center. Replaces the frame,
    /// position, and rotation. Repeatable.
    #[arg(
        value_names = ["light-index", "azimuth", "elevation", "distance"],
        long,
        num_args = 4,
        allow_negative_numbers = true,
        action = ArgAction::Append,
    )]
    light_orbit: Vec<String>,

    /// The indexed light's shadow granularity, `none`, `per-pixel`,
    /// `per-face`, or `per-corner`. Defaults to `per-corner`. Repeatable.
    #[arg(
        value_names = ["light-index", "shadow"],
        long,
        num_args = 2,
        action = ArgAction::Append,
    )]
    light_shadow: Vec<String>,

    /// The indexed directional, point, or spot light's color as a `#RRGGBB`
    /// hex color. Defaults to `#FFFFFF`. Repeatable.
    #[arg(
        value_names = ["light-index", "color"],
        long,
        num_args = 2,
        action = ArgAction::Append,
    )]
    light_color: Vec<String>,

    /// The strength scaling the indexed light's color. Defaults to `1`.
    /// Repeatable.
    #[arg(
        value_names = ["light-index", "strength"],
        long,
        num_args = 2,
        action = ArgAction::Append,
    )]
    light_strength: Vec<String>,

    /// The distance the indexed point or spot light reaches, in meters.
    /// When omitted, the light has no cutoff. Repeatable.
    #[arg(
        value_names = ["light-index", "meters"],
        long,
        num_args = 2,
        action = ArgAction::Append,
    )]
    light_range: Vec<String>,

    /// The indexed spot light's inner and outer cone half-angles in degrees.
    /// Full strength holds inside the inner angle and fades to nothing at the
    /// outer, which is at most `90`. Defaults to `0` and `45`. Repeatable.
    #[arg(
        value_names = ["light-index", "inner", "outer"],
        long,
        num_args = 3,
        action = ArgAction::Append,
    )]
    light_cone: Vec<String>,

    /// The indexed hemisphere light's color from above as a `#RRGGBB` hex
    /// color. Defaults to `#FFFFFF`. Repeatable.
    #[arg(
        value_names = ["light-index", "color"],
        long,
        num_args = 2,
        action = ArgAction::Append,
    )]
    light_sky: Vec<String>,

    /// The indexed hemisphere light's color from below as a `#RRGGBB` hex
    /// color. Defaults to `#FFFFFF`. Repeatable.
    #[arg(
        value_names = ["light-index", "color"],
        long,
        num_args = 2,
        action = ArgAction::Append,
    )]
    light_ground: Vec<String>,

    /// Rotates each node a gitignore-style hierarchy-path pattern matches by
    /// `degrees` about `axis` of its parent's frame. The rotation follows the
    /// node's rotation and holds for this render alone. Repeatable; the flags
    /// apply in order.
    #[arg(
        value_names = ["select", "axis", "degrees"],
        long,
        num_args = 3,
        allow_negative_numbers = true,
        action = ArgAction::Append,
    )]
    rotate: Vec<String>,

    /// Poses the model `seconds` into the named clip, from `0` to the clip's
    /// end. The views frame the model at rest and in the pose. Replaces a
    /// profile's `pose`.
    #[arg(
        value_names = ["clip", "seconds"],
        long,
        num_args = 2,
        allow_negative_numbers = true,
        conflicts_with_all = ["filmstrip", "play"],
        action = ArgAction::Set,
    )]
    still: Option<Vec<String>>,

    /// Poses the model at `frames` times spread evenly over the named clip, its
    /// start and end included, and draws them left to right: a view image as
    /// one row of frames, and a sheet as one row per view. The views frame the
    /// model at rest and in every frame. Takes 2 frames or more. Replaces a
    /// profile's `pose`.
    #[arg(
        value_names = ["clip", "frames"],
        long,
        num_args = 2,
        conflicts_with_all = ["play", "still"],
        action = ArgAction::Set,
    )]
    filmstrip: Option<Vec<String>>,

    /// Plays the named clip once at `fps` frames per second into the MP4s `--to
    /// mp4` writes, stopping at or before the clip's end. The views frame the
    /// model at rest and in every frame. Takes 1 frame per second or more.
    /// Replaces a profile's `pose`.
    #[arg(
        value_names = ["clip", "fps"],
        long,
        num_args = 2,
        conflicts_with_all = ["filmstrip", "still"],
        action = ArgAction::Set,
    )]
    play: Option<Vec<String>>,

    #[command(flatten)]
    selection: ObjectSelection,

    /// Prints the resolved pose of each view an image draws as its
    /// `--view-frame <view> world`, `--view-position`, and `--view-quaternion`
    /// flags on one line after the image, ready to paste back.
    #[arg(value_name = "print-camera", long = "print-camera")]
    print_camera: bool,
}

impl ObjectRender {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        let profiles = load_render_profile_set(&dependencies)?;

        let (record, images, to, posing, pose_origin) = self.record(&profiles, &dependencies)?;

        let output = self.file_output(to, &posing)?;

        let rotations = self.rotations()?;

        let mut main: VoxMain = self.input.load(&dependencies)?;

        apply_rotations(&mut main, &rotations)?;

        let object_ids = self.selection.resolve_nonempty(&main, "render")?;

        let layout = ImageLayout::new(&record, &images);

        let paths = output.map(|output| image_outputs(&output, &images));

        let poses = posing.poses(&pose_origin, &main)?;

        if let Posing::Play { fps, .. } = &posing {
            let poses = poses.expect("a play pose poses the model");

            let mut renderer = PoseRenderer::new(
                &VoxsmithDependenciesImpl,
                &main,
                &object_ids,
                &record,
                &poses,
            )?;

            let frames = poses.iter().map(|pose| renderer.render(pose));

            return self.write_videos(
                &dependencies,
                &layout,
                frames,
                *fps,
                &paths.expect("an MP4 run writes files"),
            );
        }

        // One render per pose, in time order.
        let rendered = match poses {
            None => vec![render(
                &VoxsmithDependenciesImpl,
                &main,
                &object_ids,
                &record,
            )?],

            Some(poses) => {
                let mut renderer = PoseRenderer::new(
                    &VoxsmithDependenciesImpl,
                    &main,
                    &object_ids,
                    &record,
                    &poses,
                )?;

                poses
                    .iter()
                    .map(|pose| renderer.render(pose))
                    .collect::<StdResult<_, _>>()?
            }
        };

        // A filmstrip draws a column per frame.
        let columns = match &posing {
            Posing::Filmstrip { frames, .. } => Some(*frames),

            Posing::Rest | Posing::Still { .. } | Posing::Play { .. } => None,
        };

        for (index, image) in images.iter().enumerate() {
            let output = layout.output(image, &rendered, columns)?;

            match &paths {
                Some(paths) => {
                    let path = &paths[index];
                    let png = encode_render_png(&VoxsmithDependenciesImpl, &output)?;

                    WriteFile::write_file(&dependencies, path, &png)?;
                    dependencies.write_stdout(format!("{}\n", path.display()).as_bytes())?;
                }

                None => {
                    if index > 0 {
                        dependencies.write_stdout(b"\n")?;
                    }

                    dependencies.display_image(
                        output.width(),
                        output.height(),
                        &output.to_bytes(),
                    )?;
                }
            }

            if self.print_camera {
                layout.print_cameras(&dependencies, image, &rendered[0])?;
            }
        }

        Ok(())
    }

    /// Writes `frames` at `fps` frames per second into one MP4 per image of
    /// `layout` at `paths`, then prints each path, followed under
    /// `--print-camera` by its image's cameras. Errors when ffmpeg is missing
    /// or fails, an image's side is odd, or a frame holds a see-through pixel.
    fn write_videos<D: Dependencies>(
        &self,
        dependencies: &D,
        layout: &ImageLayout,
        frames: impl Iterator<Item = StdResult<IdVec<BRenderView, RenderedView>, VoxsmithError>>,
        fps: NonZeroU32,
        paths: &[PathBuf],
    ) -> Result<()> {
        let mut writers: Vec<Option<D::Mp4Writer>> = paths.iter().map(|_| None).collect();

        let mut first = None;

        for frame in frames {
            let frame = frame?;

            for ((image, path), writer) in layout.images.iter().zip(paths).zip(&mut writers) {
                let output = layout.output(image, slice::from_ref(&frame), None)?;

                let rgb = opaque_rgb(&output, path)?;

                let writer = match writer {
                    Some(writer) => writer,

                    None => writer.insert(start_mp4(dependencies, path, &output, fps)?),
                };

                writer.write_frame(&rgb)?;
            }

            first.get_or_insert(frame);
        }

        let first = first.expect("a play pose draws 2 frames or more");

        for ((image, path), writer) in layout.images.iter().zip(paths).zip(writers) {
            writer
                .expect("a play pose starts each MP4 on its first frame")
                .finish()?;

            dependencies.write_stdout(format!("{}\n", path.display()).as_bytes())?;

            if self.print_camera {
                layout.print_cameras(dependencies, image, &first)?;
            }
        }

        Ok(())
    }

    /// The path one image writes to `to`: `--file-stem` or the input's stem
    /// followed by `posing`'s suffix, beside the input. `None` under the
    /// terminal, where a `--file-stem` errors. An empty stem or one holding a
    /// path separator errors.
    fn file_output(&self, to: OutputKind, posing: &Posing) -> Result<Option<PathBuf>> {
        let extension = match to {
            OutputKind::Terminal => {
                if self.file_stem.is_some() {
                    return Err(Error::usage(
                        "--file-stem names the written files, and the output is the terminal; \
                         give --to png",
                    ));
                }

                return Ok(None);
            }

            OutputKind::Png => "png",

            OutputKind::Mp4 => "mp4",
        };

        let mut output = self.input.output_path(None, extension);

        if let Some(suffix) = posing.stem_suffix() {
            let stem = output
                .file_stem()
                .expect("the input path carries a file name")
                .to_string_lossy()
                .into_owned();

            output.set_file_name(format!("{stem}-{suffix}.{extension}"));
        }

        if let Some(stem) = &self.file_stem {
            if stem.is_empty() || stem.contains(['/', '\\']) {
                return Err(Error::usage(format!(
                    "--file-stem names the files beside the input, and `{stem}` is empty or \
                     holds a path separator"
                )));
            }

            output.set_file_name(format!("{stem}.{extension}"));
        }

        Ok(Some(output))
    }

    /// How `--still`, `--filmstrip`, or `--play` poses the model, beside the
    /// flag, `None` without any.
    fn pose_flag(&self) -> Result<Option<(Posing, &'static str)>> {
        if let Some(values) = &self.still {
            let flag = "--still";
            let [clip, seconds] = two_values(values);

            let posing = Posing::Still {
                clip: clip.clone(),
                time: parse_flag_from_str::<StillSeconds>(flag, seconds)?.0,
            };

            return Ok(Some((posing, flag)));
        }

        if let Some(values) = &self.filmstrip {
            let flag = "--filmstrip";
            let [clip, frames] = two_values(values);

            let posing = Posing::Filmstrip {
                clip: clip.clone(),
                frames: parse_flag_from_str::<FilmstripFrames>(flag, frames)?.0,
            };

            return Ok(Some((posing, flag)));
        }

        if let Some(values) = &self.play {
            let flag = "--play";
            let [clip, fps] = two_values(values);

            let posing = Posing::Play {
                clip: clip.clone(),
                fps: parse_flag_from_str::<PlayFps>(flag, fps)?.0,
            };

            return Ok(Some((posing, flag)));
        }

        Ok(None)
    }

    /// The `--rotate` flags, each a node pattern beside the axis and degrees
    /// it turns by.
    fn rotations(&self) -> Result<Vec<(&String, TyAxis3, f64)>> {
        flag_occurrences::<3>(&self.rotate)
            .map(|[select, axis, degrees]| {
                let flag = "--rotate";

                Ok((
                    select,
                    parse_flag_value::<TyAxis3>(flag, axis)?,
                    parse_flag_f64(flag, degrees)?,
                ))
            })
            .collect()
    }

    /// The record the flags and the profile stack lower into, with the run's
    /// images, output, and pose.
    fn record(
        &self,
        profiles: &ProfileSet<RenderProfile>,
        files: &impl ReadFile,
    ) -> Result<(RenderRecord, Vec<ImageRecord>, OutputKind, Posing, String)> {
        let pose_flag = self.pose_flag()?;
        let pose_flagged = pose_flag.is_some();

        let mut stack = RenderProfileStack::new(profiles);

        stack.land_profiles("--profile", &self.profile)?;
        stack.land_view_sets("--views-from", &self.views_from)?;
        stack.land_image_sets("--images-from", &self.images_from)?;
        stack.land_rigs("--lights-from", &self.lights_from)?;

        let mut views = ViewTable::default();

        self.lower_views(&mut views)?;

        let mut images = ImageTable::default();

        self.lower_images(&mut images)?;

        if views.is_empty() && !stack.has_views() && images.is_empty() && !stack.has_images() {
            let hero = ["hero".to_owned()];

            stack.land_view_sets("the default view", &hero)?;
            stack.land_image_sets("the default view", &hero)?;
        }

        let declared = self.declared_lights()?;

        if declared.is_empty() && !stack.has_rig() {
            stack.land_rigs("the default rig", &["studio".to_owned()])?;
        }

        let (stack, setters) = stack.finish()?;

        let to = flag_or_profile(self.to, stack.to, OutputKind::Terminal);

        let (posing, pose_origin) = match (pose_flag, stack.pose) {
            (Some((posing, flag)), _) => (posing, flag.to_owned()),

            (None, Some(pose)) => {
                let setter = setters
                    .pose
                    .expect("a stacked pose has the profile that set it");

                (profile_posing(pose), format!("the profile `{setter}`"))
            }

            (None, None) => (Posing::Rest, "the default pose".to_owned()),
        };

        check_output(to, &posing, self.to.is_some(), pose_flagged)?;

        let mut lights = if declared.is_empty() {
            let rig = stack.lights.as_deref().ok_or_else(|| {
                Error::usage("the run sets no rig, and the default profile `studio` sets none")
            })?;

            LightTable::from_rig(rig)
        } else {
            LightTable::declared(&declared)?
        };

        self.lower_lights(&mut lights)?;

        let first_flags = views.first_flags().clone();

        // Until a flag declares an image, each view a flag creates takes an
        // image of its name.
        if images.is_empty() {
            for (name, flag) in &first_flags {
                if !stack.views.contains_key(name) {
                    images.image(flag, name)?;
                }
            }
        }

        let views = views.finish(stack.views)?;
        let images = images.finish(stack.images, &setters.images)?;

        check_images(&views, &images, &first_flags)?;

        let views = views
            .into_vec()
            .into_iter()
            .filter(|view| {
                images
                    .iter()
                    .any(|image| image.views().contains(&view.name))
            })
            .collect();

        let lights = lights.finish()?;

        let sun = (lights.iter().enumerate_ids())
            .find(|(_, light)| matches!(light, LightRecord::Directional { .. }))
            .map(|(light_id, _)| light_id);

        // The flags' sky goes over the profiles' whole.
        let sky = if self.sky.is_some()
            || self.sky_file.is_some()
            || self.sky_key.is_some()
            || self.sky_background.is_some()
        {
            choose_sky(
                self.sky.clone(),
                self.sky_file.clone(),
                self.sky_key.clone(),
                self.sky_background,
            )
            .map_err(Error::usage)?
        } else {
            stack.sky
        };

        let reflections = self.reflections.or(stack.reflections.map(|named| named.0));

        let background = load_background_record(sky.as_ref(), reflections, sun, files)?;

        let record = RenderRecord {
            width: self.width.or(stack.width).map_or(1024, u32::from),
            height: self.height.or(stack.height).map_or(1024, u32::from),
            background,
            occlusion: flag_or_profile(self.occlusion, stack.occlusion, RenderOcclusion::Corner),
            scene_scale: self
                .scene_scale
                .or(stack.scene_scale)
                .map_or(1.0, |size| size.0),
            bloom: self.bloom(stack.bloom),
            views,
            lights,
        };

        Ok((record, images, to, posing, pose_origin))
    }

    /// The flags' bloom over the profiles' `profile`.
    fn bloom(&self, profile: Option<BloomEntry>) -> RenderBloom {
        let flagged = self.bloom_strength.is_some()
            || self.bloom_radius.is_some()
            || self.bloom_threshold.is_some();

        let Some(bloom) = profile.or_else(|| flagged.then(BloomEntry::default)) else {
            return RenderBloom::default();
        };

        RenderBloom {
            strength: self.bloom_strength.unwrap_or(bloom.strength).0,
            radius: self.bloom_radius.unwrap_or(bloom.radius).0,
            threshold: self.bloom_threshold.unwrap_or(bloom.threshold).0,
        }
    }

    /// Fills `views` from every flag that takes a view name.
    fn lower_views(&self, views: &mut ViewTable) -> Result<()> {
        for [name, frame] in flag_occurrences::<2>(&self.view_frame) {
            let flag = "--view-frame";
            let frame = parse_flag_value::<TransformFrame>(flag, frame)?;

            views.view(flag, name)?.set_frame(flag, frame)?;
        }

        for [name, path] in flag_occurrences::<2>(&self.view_node) {
            let flag = "--view-node";

            views.view(flag, name)?.set_node(flag, path.clone())?;
        }

        for [name, x, y, z] in flag_occurrences::<4>(&self.view_position) {
            let flag = "--view-position";
            let position = parse_flag_vector(flag, [x, y, z])?;

            views.view(flag, name)?.set_position(flag, position)?;
        }

        for [name, x, y, z, w] in flag_occurrences::<5>(&self.view_quaternion) {
            let flag = "--view-quaternion";
            let rotation = Rotation::Quaternion {
                value: parse_flag_quaternion(flag, [x, y, z, w])?,
            };

            views.view(flag, name)?.set_rotation(flag, rotation)?;
        }

        for [name, x, y, z] in flag_occurrences::<4>(&self.view_euler) {
            let flag = "--view-euler";
            let rotation = Rotation::Euler {
                value: parse_flag_vector(flag, [x, y, z])?,
                unit: TyAngleUnit::Degrees,
            };

            views.view(flag, name)?.set_rotation(flag, rotation)?;
        }

        for [name, x, y, z] in flag_occurrences::<4>(&self.view_look_at) {
            let flag = "--view-look-at";
            let rotation = Rotation::LookAt {
                target: Some(parse_flag_vector(flag, [x, y, z])?),
            };

            views.view(flag, name)?.set_rotation(flag, rotation)?;
        }

        for [name, azimuth, elevation] in flag_occurrences::<3>(&self.view_angles) {
            let flag = "--view-angles";
            let rotation = Rotation::Angles {
                azimuth: parse_flag_f64(flag, azimuth)?,
                elevation: parse_flag_f64(flag, elevation)?,
            };

            views.view(flag, name)?.set_rotation(flag, rotation)?;
        }

        for [name, azimuth, elevation, distance] in flag_occurrences::<4>(&self.view_orbit) {
            let flag = "--view-orbit";
            let orbit = PoseTransform::Orbit {
                azimuth: parse_flag_f64(flag, azimuth)?,
                elevation: parse_flag_f64(flag, elevation)?,
                distance: parse_fit_or_fixed(flag, distance)?,
                center: None,
            };

            views.view(flag, name)?.set_orbit(flag, orbit)?;
        }

        for [name, projection] in flag_occurrences::<2>(&self.view_projection) {
            let flag = "--view-projection";
            let projection = parse_flag_value::<ProjectionKind>(flag, projection)?;

            views.view(flag, name)?.set_projection(flag, projection)?;
        }

        for [name, fov] in flag_occurrences::<2>(&self.view_fov) {
            let flag = "--view-fov";
            let fov = parse_flag_from_str::<FieldOfView>(flag, fov)?.0;

            views.view(flag, name)?.set_fov(flag, fov)?;
        }

        for [name, scale] in flag_occurrences::<2>(&self.view_scale) {
            let flag = "--view-scale";
            let scale = parse_fit_or_fixed(flag, scale)?;

            views.view(flag, name)?.set_scale(flag, scale)?;
        }

        for [name, glob] in flag_occurrences::<2>(&self.view_select) {
            views.view("--view-select", name)?.push_select(glob.clone());
        }

        Ok(())
    }

    /// Fills `images` from every flag that takes an image name.
    fn lower_images(&self, images: &mut ImageTable) -> Result<()> {
        for name in &self.image {
            images.image("--image", name)?;
        }

        for [name, kind] in flag_occurrences::<2>(&self.image_kind) {
            let flag = "--image-kind";
            let kind = parse_flag_value::<ImageKind>(flag, kind)?;

            images.image(flag, name)?.set_kind(flag, kind)?;
        }

        for [name, view] in flag_occurrences::<2>(&self.image_view) {
            let flag = "--image-view";

            images.image(flag, name)?.set_view(flag, view.clone())?;
        }

        for [name, view] in flag_occurrences::<2>(&self.image_views) {
            images.image("--image-views", name)?.push_view(view.clone());
        }

        for [name, width] in flag_occurrences::<2>(&self.image_border_width) {
            let flag = "--image-border-width";
            let width = parse_flag_from_str::<u32>(flag, width)?;

            images.image(flag, name)?.set_border_width(flag, width)?;
        }

        for [name, color] in flag_occurrences::<2>(&self.image_border_color) {
            let flag = "--image-border-color";
            let color = parse_flag_from_str::<SrgbColor>(flag, color)?.0;

            images.image(flag, name)?.set_border_color(flag, color)?;
        }

        Ok(())
    }

    /// The `--light` declarations, each an index with its kind.
    fn declared_lights(&self) -> Result<Vec<(u32, LightKind)>> {
        flag_occurrences::<2>(&self.light)
            .map(|[index, kind]| {
                let flag = "--light";

                Ok((
                    parse_flag_index(flag, index)?,
                    parse_flag_value::<LightKind>(flag, kind)?,
                ))
            })
            .collect()
    }

    /// Fills `lights` from every flag that takes a light index.
    fn lower_lights(&self, lights: &mut LightTable) -> Result<()> {
        for [index, frame] in flag_occurrences::<2>(&self.light_frame) {
            let flag = "--light-frame";
            let frame = parse_flag_value::<TransformFrame>(flag, frame)?;

            lights.light(flag, index)?.set_frame(flag, frame)?;
        }

        for [index, path] in flag_occurrences::<2>(&self.light_node) {
            let flag = "--light-node";

            lights.light(flag, index)?.set_node(flag, path.clone())?;
        }

        for [index, x, y, z] in flag_occurrences::<4>(&self.light_position) {
            let flag = "--light-position";
            let position = parse_flag_vector(flag, [x, y, z])?;

            lights.light(flag, index)?.set_position(flag, position)?;
        }

        for [index, x, y, z, w] in flag_occurrences::<5>(&self.light_quaternion) {
            let flag = "--light-quaternion";
            let rotation = Rotation::Quaternion {
                value: parse_flag_quaternion(flag, [x, y, z, w])?,
            };

            lights.light(flag, index)?.set_rotation(flag, rotation)?;
        }

        for [index, x, y, z] in flag_occurrences::<4>(&self.light_euler) {
            let flag = "--light-euler";
            let rotation = Rotation::Euler {
                value: parse_flag_vector(flag, [x, y, z])?,
                unit: TyAngleUnit::Degrees,
            };

            lights.light(flag, index)?.set_rotation(flag, rotation)?;
        }

        for [index, x, y, z] in flag_occurrences::<4>(&self.light_look_at) {
            let flag = "--light-look-at";
            let rotation = Rotation::LookAt {
                target: Some(parse_flag_vector(flag, [x, y, z])?),
            };

            lights.light(flag, index)?.set_rotation(flag, rotation)?;
        }

        for [index, azimuth, elevation] in flag_occurrences::<3>(&self.light_angles) {
            let flag = "--light-angles";
            let rotation = Rotation::Angles {
                azimuth: parse_flag_f64(flag, azimuth)?,
                elevation: parse_flag_f64(flag, elevation)?,
            };

            lights.light(flag, index)?.set_rotation(flag, rotation)?;
        }

        for [index, azimuth, elevation, distance] in flag_occurrences::<4>(&self.light_orbit) {
            let flag = "--light-orbit";
            let azimuth = parse_flag_f64(flag, azimuth)?;
            let elevation = parse_flag_f64(flag, elevation)?;
            let distance = parse_flag_from_str::<PositiveF64>(flag, distance)?.0;

            lights
                .light(flag, index)?
                .set_orbit(flag, azimuth, elevation, distance)?;
        }

        for [index, shadow] in flag_occurrences::<2>(&self.light_shadow) {
            let flag = "--light-shadow";
            let shadow = parse_flag_value::<RenderShadow>(flag, shadow)?;

            lights.light(flag, index)?.set_shadow(flag, shadow)?;
        }

        for [index, color] in flag_occurrences::<2>(&self.light_color) {
            let flag = "--light-color";
            let color = parse_flag_from_str::<SrgbColor>(flag, color)?.to_linear();

            lights.light(flag, index)?.set_color(flag, color)?;
        }

        for [index, strength] in flag_occurrences::<2>(&self.light_strength) {
            let flag = "--light-strength";
            let strength = parse_flag_from_str::<NonNegativeF64>(flag, strength)?.0;

            lights.light(flag, index)?.set_strength(flag, strength)?;
        }

        for [index, range] in flag_occurrences::<2>(&self.light_range) {
            let flag = "--light-range";
            let range = parse_flag_from_str::<PositiveF64>(flag, range)?.0;

            lights.light(flag, index)?.set_range(flag, range)?;
        }

        for [index, inner, outer] in flag_occurrences::<3>(&self.light_cone) {
            let flag = "--light-cone";
            let inner = parse_flag_from_str::<NonNegativeF64>(flag, inner)?.0;
            let outer = parse_flag_from_str::<NonNegativeF64>(flag, outer)?.0;

            lights.light(flag, index)?.set_cone(flag, inner, outer)?;
        }

        for [index, sky] in flag_occurrences::<2>(&self.light_sky) {
            let flag = "--light-sky";
            let sky = parse_flag_from_str::<SrgbColor>(flag, sky)?.to_linear();

            lights.light(flag, index)?.set_sky(flag, sky)?;
        }

        for [index, ground] in flag_occurrences::<2>(&self.light_ground) {
            let flag = "--light-ground";
            let ground = parse_flag_from_str::<SrgbColor>(flag, ground)?.to_linear();

            lights.light(flag, index)?.set_ground(flag, ground)?;
        }

        Ok(())
    }
}

/// Errors unless each image of `images` draws views of `views` and each view
/// a flag of `first_flags` mentions shows in an image.
fn check_images(
    views: &IdVec<BRenderView, ViewRecord>,
    images: &[ImageRecord],
    first_flags: &BTreeMap<String, String>,
) -> Result<()> {
    if images.is_empty() {
        return Err(Error::usage(
            "the run sets views and no image; give --image or a profile with images",
        ));
    }

    for image in images {
        if let Some(view) = image
            .views()
            .iter()
            .find(|view| !views.iter().any(|record| record.name == **view))
        {
            return Err(Error::usage(format!(
                "image `{}` draws the view `{view}`, which the run does not set",
                image.name()
            )));
        }
    }

    for (name, flag) in first_flags {
        if !images.iter().any(|image| image.views().contains(name)) {
            return Err(Error::usage(format!(
                "{flag} sets the view `{name}`, which no image draws; give --image {name}"
            )));
        }
    }

    Ok(())
}

/// Errors unless the output `to` and `posing` fit: an MP4 takes a play pose,
/// and a play pose takes an MP4. When a flag set only one side, the hint
/// changes the other.
fn check_output(
    to: OutputKind,
    posing: &Posing,
    to_flagged: bool,
    pose_flagged: bool,
) -> Result<()> {
    let pose = match posing {
        Posing::Rest => "no pose",

        Posing::Still { .. } => "a still pose",

        Posing::Filmstrip { .. } => "a filmstrip pose",

        Posing::Play { .. } if to == OutputKind::Mp4 => return Ok(()),

        Posing::Play { .. } => {
            let hint = if to_flagged && !pose_flagged {
                "--still <clip> <seconds> or --filmstrip <clip> <frames>"
            } else {
                "--to mp4"
            };

            return Err(Error::usage(format!(
                "a play pose writes MP4s, and the output is `{}`; give {hint}",
                to.name()
            )));
        }
    };

    if to == OutputKind::Mp4 {
        let hint = if pose_flagged && !to_flagged {
            "--to png or --to terminal"
        } else {
            "--play <clip> <fps>"
        };

        return Err(Error::usage(format!(
            "an MP4 takes a play pose, and the run sets {pose}; give {hint}"
        )));
    }

    Ok(())
}

/// The pose a profile's `pose` sets.
fn profile_posing(pose: PoseEntry) -> Posing {
    match pose {
        PoseEntry::Filmstrip { clip, frames } => Posing::Filmstrip {
            clip,
            frames: frames.0,
        },

        PoseEntry::Play { clip, fps } => Posing::Play { clip, fps: fps.0 },

        PoseEntry::Still { clip, seconds } => Posing::Still {
            clip,
            time: seconds.0,
        },
    }
}

/// The file each of `images` writes. The only image, or else the only sheet,
/// takes `output`, and each other image appends `-<name>` to the stem.
fn image_outputs(output: &Path, images: &[ImageRecord]) -> Vec<PathBuf> {
    let sheets: Vec<_> = images
        .iter()
        .enumerate()
        .filter(|(_, image)| matches!(image, ImageRecord::Sheet { .. }))
        .map(|(index, _)| index)
        .collect();

    let bare = match (images, sheets.as_slice()) {
        ([_], _) => Some(0),
        (_, [sheet]) => Some(*sheet),
        _ => None,
    };

    let stem = output
        .file_stem()
        .expect("the output path carries a file name")
        .to_string_lossy();

    let extension = output
        .extension()
        .expect("the output path carries an extension")
        .to_string_lossy();

    images
        .iter()
        .enumerate()
        .map(|(index, image)| {
            if bare == Some(index) {
                return output.to_path_buf();
            }

            output.with_file_name(format!("{stem}-{}.{extension}", image.name()))
        })
        .collect()
}

/// The images of a run and the views each draws.
struct ImageLayout<'a> {
    record: &'a RenderRecord,

    images: &'a [ImageRecord],

    view_ids: HashMap<&'a str, U32Id<BRenderView>>,
}

impl<'a> ImageLayout<'a> {
    fn new(record: &'a RenderRecord, images: &'a [ImageRecord]) -> Self {
        let view_ids = record
            .views
            .iter()
            .enumerate_ids()
            .map(|(view_id, view)| (view.name.as_str(), view_id))
            .collect();

        Self {
            record,
            images,
            view_ids,
        }
    }

    /// The views `image` draws, in its order.
    fn drawn(&self, image: &ImageRecord) -> Vec<U32Id<BRenderView>> {
        image
            .views()
            .iter()
            .map(|name| self.view_ids[name.as_str()])
            .collect()
    }

    /// The picture `image` makes of `rendered`, one render per pose. Under
    /// `columns`, each drawn view's poses run in a row.
    fn output<'b>(
        &self,
        image: &ImageRecord,
        rendered: &'b [IdVec<BRenderView, RenderedView>],
        columns: Option<NonZeroU32>,
    ) -> Result<Cow<'b, RenderOutput>> {
        let tiles: Vec<_> = self
            .drawn(image)
            .into_iter()
            .flat_map(|view_id| {
                rendered
                    .iter()
                    .map(move |views| &views[view_id.to_usize_id()].image)
            })
            .collect();

        let (border_width, border_color) = match image {
            ImageRecord::Sheet {
                border_width,
                border_color,
                ..
            } => (*border_width, *border_color),

            ImageRecord::View { .. } => (DEFAULT_BORDER_WIDTH, DEFAULT_BORDER_COLOR),
        };

        // A slot no tile fills takes the background's color, or stays clear
        // under a sky.
        let empty = (self.record.background.color()).unwrap_or(TySrgbaU8::new(0, 0, 0, 0));

        Ok(match (image, columns) {
            (ImageRecord::View { .. }, None) => Cow::Borrowed(tiles[0]),

            (ImageRecord::Sheet { .. }, None) => Cow::Owned(
                RenderOutput::tiled(&tiles, border_width, border_color, empty)
                    .map_err(VoxsmithError::from)?,
            ),

            (_, Some(columns)) => Cow::Owned(
                RenderOutput::grid(&tiles, columns, border_width, border_color, empty)
                    .map_err(VoxsmithError::from)?,
            ),
        })
    }

    /// Prints the camera of each view `image` draws, as `rendered` resolved
    /// it.
    fn print_cameras(
        &self,
        dependencies: &impl Dependencies,
        image: &ImageRecord,
        rendered: &IdVec<BRenderView, RenderedView>,
    ) -> Result<()> {
        for view_id in self.drawn(image) {
            let view_id = view_id.to_usize_id();

            let line = camera_line(&self.record.views[view_id].name, &rendered[view_id].view);

            dependencies.write_stdout(line.as_bytes())?;
        }

        Ok(())
    }
}

/// The pixels of `output` as 8-bit RGB for the MP4 at `path`. Errors on a
/// see-through pixel, which H.264 cannot hold.
fn opaque_rgb(output: &RenderOutput, path: &Path) -> Result<Vec<u8>> {
    let rgba = output.to_bytes();

    let mut rgb = Vec::with_capacity(rgba.len() / 4 * 3);

    for pixel in rgba.chunks_exact(4) {
        if pixel[3] != u8::MAX {
            return Err(Error::usage(format!(
                "an MP4 holds H.264, which holds no alpha, and a frame of {} holds a \
                 see-through pixel; give an opaque background",
                path.display()
            )));
        }

        rgb.extend_from_slice(&pixel[..3]);
    }

    Ok(rgb)
}

/// Starts the MP4 at `path` at the size of its first frame `output`. Errors
/// on an odd side, which H.264 cannot hold, or a missing ffmpeg.
fn start_mp4<D: Dependencies>(
    dependencies: &D,
    path: &Path,
    output: &RenderOutput,
    fps: NonZeroU32,
) -> Result<D::Mp4Writer> {
    let (width, height) = (output.width(), output.height());

    if width % 2 == 1 || height % 2 == 1 {
        return Err(Error::usage(format!(
            "an MP4 holds H.264, which takes an even width and height, and {} is \
             {width}x{height}",
            path.display()
        )));
    }

    dependencies
        .start_mp4(path, width, height, fps)
        .map_err(|error| match error.kind() {
            ErrorKind::NotFound => {
                Error::usage("the run encodes its MP4s through ffmpeg, and no ffmpeg is on PATH")
            }

            _ => error.into(),
        })
}

/// The resolved pose of the view `name` as the flags that reproduce it, on
/// one line.
fn camera_line(name: &str, view: &RenderView) -> String {
    let position = view.pose.position;
    let rotation = view.pose.rotation;

    format!(
        "--view-frame {name} world --view-position {name} {} {} {} --view-quaternion {name} {} {} \
         {} {}\n",
        position.x, position.y, position.z, rotation.x, rotation.y, rotation.z, rotation.w
    )
}

/// Rotates the nodes each of the `--rotate` flags `rotations` matches in
/// `main`, in flag order. A pattern matching no node errors.
fn apply_rotations<T: VoxExt>(
    main: &mut VoxMain<T>,
    rotations: &[(&String, TyAxis3, f64)],
) -> Result<()> {
    for &(select, axis, degrees) in rotations {
        let node_ids = select_nodes(main, slice::from_ref(select), &[])?;

        if node_ids.is_empty() {
            return Err(Error::usage(format!("--rotate `{select}` matches no node")));
        }

        rotate_nodes(main, &node_ids, axis, degrees)?;
    }

    Ok(())
}

/// Parses a token of `flag` through its `FromStr`.
fn parse_flag_from_str<T: FromStr<Err: Display>>(flag: &str, text: &str) -> Result<T> {
    text.parse()
        .map_err(|reason| Error::usage(format!("{flag}: {reason}")))
}

/// Parses a finite number token of `flag`.
fn parse_flag_f64(flag: &str, text: &str) -> Result<f64> {
    let number = text
        .parse::<f64>()
        .map_err(|_| Error::usage(format!("{flag} takes a number, not `{text}`")))?;

    if !number.is_finite() {
        return Err(Error::usage(format!(
            "{flag} takes a finite number, not `{text}`"
        )));
    }

    Ok(number)
}

/// The values of a flag clap takes two of.
fn two_values(values: &[String]) -> &[String; 2] {
    values
        .try_into()
        .expect("clap's num_args guarantees two values")
}

/// Parses the three number tokens of `flag` as a vector.
fn parse_flag_vector(flag: &str, [x, y, z]: [&String; 3]) -> Result<TyVector3F64> {
    Ok(TyVector3F64::new(
        parse_flag_f64(flag, x)?,
        parse_flag_f64(flag, y)?,
        parse_flag_f64(flag, z)?,
    ))
}

/// Parses the four number tokens of `flag` as a unit quaternion.
fn parse_flag_quaternion(flag: &str, [x, y, z, w]: [&String; 4]) -> Result<TyQuaternionF64> {
    let components = [
        parse_flag_f64(flag, x)?,
        parse_flag_f64(flag, y)?,
        parse_flag_f64(flag, z)?,
        parse_flag_f64(flag, w)?,
    ];

    UnitQuaternion::try_from(components)
        .map(|quaternion| quaternion.0)
        .map_err(|reason| Error::usage(format!("{flag}: {reason}")))
}

/// Parses a length token of `flag`: `fit` or a positive number.
fn parse_fit_or_fixed(flag: &str, text: &str) -> Result<FitOrFixed> {
    if text == "fit" {
        return Ok(FitOrFixed::Fit);
    }

    let length = text.parse::<PositiveF64>().map_err(|_| {
        Error::usage(format!(
            "{flag} takes `fit` or a positive number, not `{text}`"
        ))
    })?;

    Ok(FitOrFixed::Fixed(length.0))
}

/// The sky entry `text` writes as JSON, for `--sky`.
fn parse_sky(text: &str) -> StdResult<SkyEntry, String> {
    serde_json::from_str(text).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use crate::{
        DependenciesImpl, Result,
        commands::{
            ImageRecord, ObjectRender, OutputKind, PoseEntry, Posing, RenderProfile,
            built_in_render_profiles, built_in_sdf_doc_config,
            object::object_render::object_render::{apply_rotations, camera_line, image_outputs},
        },
        owned_names,
    };
    use branded_id::U32Id;
    use clap::Parser;
    use image::{ImageFormat, Rgba, RgbaImage};
    use sdfj::SdfjFile;
    use sdfj_sdfcore::from_sdfj_file;
    use serde_json::json;
    use std::{
        collections::BTreeMap,
        fs,
        num::NonZeroU32,
        path::{Path, PathBuf},
    };
    use tempfile::TempDir;
    use ty_math::{
        TyAngleUnit, TyLinSrgbF64, TyPoseF64, TyQuaternionF64, TySrgbU8, TySrgbaU8, TyVector3F64,
    };
    use ty_preferences::ProfileSet;
    use voxcore::{VoxHierarchyNode, VoxMain};
    use voxsmith::{
        dependencies::DependenciesImpl as VoxsmithDependenciesImpl,
        operations::{
            object::{
                BackgroundRecord, FitOrFixed, LightRecord, PoseTransform, PositionTransform,
                RenderBloom, RenderOcclusion, RenderProjection, RenderRecord, RenderReflections,
                RenderShadow, RenderView, Rotation, RotationTransform, SkyBackgroundRecord,
                SkyRecord, SkySpritePlacement, SkySpriteRecord, SpotTransform, ViewProjection,
                ViewRecord, render,
            },
            sdf_doc::{SdfSampleOptions, sample, to_vox_main},
        },
        utilities::{FillMode, FlattenMode, GridResolution, VoxelFrame},
    };

    /// The command parsed from the whitespace-separated `flags` after the
    /// input.
    fn parse(flags: &str) -> ObjectRender {
        let argv = format!("render model.voxj {flags}");
        ObjectRender::try_parse_from(argv.split_whitespace()).unwrap()
    }

    /// The record `flags` lower into over `profiles`, or the error they raise.
    fn try_record_over(profiles: &ProfileSet<RenderProfile>, flags: &str) -> Result<RenderRecord> {
        parse(flags)
            .record(profiles, &DependenciesImpl)
            .map(|(record, ..)| record)
    }

    /// The images `flags` write over the built-ins beside the names of the
    /// views the record holds, or the error they raise.
    fn try_images(flags: &str) -> Result<(Vec<ImageRecord>, Vec<String>)> {
        let (record, images, ..) = parse(flags).record(
            &ProfileSet::layered(built_in_render_profiles(), []),
            &DependenciesImpl,
        )?;

        let names = record.views.iter().map(|view| view.name.clone()).collect();

        Ok((images, names))
    }

    /// The names of the images `flags` write over the built-ins.
    fn image_names(flags: &str) -> Vec<String> {
        let (images, _) = try_images(flags).unwrap();

        images.iter().map(|image| image.name().to_owned()).collect()
    }

    /// The error `flags` raise over the built-ins.
    fn image_error(flags: &str) -> String {
        try_images(flags).unwrap_err().to_string()
    }

    /// A `view` image of `view` named `name`.
    fn view_image(name: &str, view: &str) -> ImageRecord {
        ImageRecord::View {
            name: name.to_owned(),
            view: view.to_owned(),
        }
    }

    /// The record `flags` lower into over the built-ins, or the error they
    /// raise.
    fn try_record(flags: &str) -> Result<RenderRecord> {
        try_record_over(&ProfileSet::layered(built_in_render_profiles(), []), flags)
    }

    /// The built-ins under one `.vxlconfig` layer holding the profiles
    /// `entries` defines as json.
    fn built_ins_under(entries: &[(&str, &str)]) -> ProfileSet<RenderProfile> {
        built_ins_under_config(PathBuf::from("/repo/.vxlconfig"), entries)
    }

    /// The built-ins under the `.vxlconfig` at `config` holding the profiles
    /// `entries` defines as json.
    fn built_ins_under_config(
        config: PathBuf,
        entries: &[(&str, &str)],
    ) -> ProfileSet<RenderProfile> {
        let layer: BTreeMap<String, RenderProfile> = entries
            .iter()
            .map(|(name, json)| ((*name).to_owned(), serde_json::from_str(json).unwrap()))
            .collect();

        ProfileSet::layered(built_in_render_profiles(), [(config, layer)])
    }

    /// A profile whose sky is `key` of the `*.sky.json` at `path`.
    fn file_sky(path: &str, key: &str) -> String {
        json!({ "sky": { "kind": "file", "path": path, "key": key } }).to_string()
    }

    /// A new directory holding `sky.sky.json` and a `.vxlconfig` with the
    /// profiles `entries` defines as JSON, layered over the built-ins. The
    /// file's skies:
    ///
    /// 1. `noon` has 2-pixel gray faces and places an orange sprite as its
    ///    sun
    /// 2. `still` places the same sprite unmarked, so it keeps its rotation
    /// 3. `broken` takes its faces from a text file
    fn beside_a_sky(entries: &[(&str, &str)]) -> (TempDir, ProfileSet<RenderProfile>) {
        let directory = tempfile::tempdir().unwrap();
        let square = |name: &str, color: [u8; 4]| {
            RgbaImage::from_pixel(2, 2, Rgba(color))
                .save_with_format(directory.path().join(name), ImageFormat::Png)
                .unwrap();
        };

        square("face.png", [90, 90, 90, 255]);
        square("sun.png", [200, 100, 50, 255]);
        fs::write(directory.path().join("notes.txt"), "not a png").unwrap();

        let cube = |image: &str| json!({ "kind": "cube", "posX": image, "negX": image, "posY": image, "negY": image, "posZ": image, "negZ": image });
        let sun = json!({ "image": "sun.png", "width": 8.0, "rotation": [0.0, 0.0, 0.0, 1.0], "sun": true });
        let still = json!({ "image": "sun.png", "width": 8.0, "rotation": [0.0, 0.0, 0.0, 1.0] });
        let sky = json!({
            "version": 2,
            "main": {
                "runtimeState": {
                    "skies": {
                        "noon": { "background": cube("face.png"), "strength": 0.5, "sprites": [sun] },
                        "still": { "background": cube("face.png"), "sprites": [still] },
                        "broken": { "background": cube("notes.txt") }
                    }
                }
            }
        });
        fs::write(directory.path().join("sky.sky.json"), sky.to_string()).unwrap();

        let profiles = built_ins_under_config(directory.path().join(".vxlconfig"), entries);

        (directory, profiles)
    }

    /// The record `flags` lower into.
    fn record(flags: &str) -> RenderRecord {
        try_record(flags).unwrap()
    }

    /// The error `flags` raise.
    fn error_of(flags: &str) -> String {
        try_record(flags).unwrap_err().to_string()
    }

    /// The one view of `record`.
    fn view(record: &RenderRecord) -> &ViewRecord {
        let [view] = record.views.as_slice() else {
            panic!("one view, got {:?}", record.views);
        };
        view
    }

    /// The one light of `record`.
    fn light(record: &RenderRecord) -> &LightRecord {
        let [light] = record.lights.as_slice() else {
            panic!("one light, got {:?}", record.lights);
        };
        light
    }

    /// Whether `a` and `b` are the same color to a rounding.
    fn same_color(a: TyLinSrgbF64, b: TyLinSrgbF64) -> bool {
        (a.red - b.red).abs() < 1e-6
            && (a.green - b.green).abs() < 1e-6
            && (a.blue - b.blue).abs() < 1e-6
    }

    #[test]
    fn the_bare_record_renders_hero_under_studio_at_the_defaults() {
        let record = record("");

        assert_eq!((record.width, record.height), (1024, 1024));
        assert_eq!(
            record.background,
            BackgroundRecord::Color(TySrgbaU8::new(255, 255, 255, 255))
        );
        assert_eq!(record.occlusion, RenderOcclusion::Corner);
        assert_eq!(record.scene_scale, 1.0);
        assert_eq!(record.bloom, RenderBloom::default());

        let hero = view(&record);
        assert_eq!(hero.name, "hero");
        assert_eq!(
            hero.transform,
            PoseTransform::Orbit {
                azimuth: 45.0,
                elevation: 30.0,
                distance: FitOrFixed::Fit,
                center: None,
            }
        );
        assert_eq!(hero.projection, ViewProjection::Perspective { fov: 35.0 });
        assert!(hero.select.is_empty());

        let [key, fill] = record.lights.as_slice() else {
            panic!("studio holds two lights");
        };
        assert!(matches!(
            key,
            LightRecord::Directional {
                transform: RotationTransform::Camera {
                    rotation: Rotation::Angles {
                        azimuth: -30.0,
                        elevation: 30.0
                    }
                },
                shadow: RenderShadow::PerCorner,
                ..
            }
        ));
        assert!(matches!(fill, LightRecord::Hemisphere { strength, .. } if *strength == 0.78));
    }

    #[test]
    fn the_image_flags_lower_into_the_record() {
        let clear = record("--sky-background #FFFFFF00");
        assert_eq!(
            clear.background,
            BackgroundRecord::Sky(SkyRecord {
                background: SkyBackgroundRecord::Color(TySrgbaU8::new(255, 255, 255, 0)),
                strength: 1.0,
                reflections: RenderReflections::Sky,
                sprites: Vec::new(),
            })
        );

        let record = record(
            "--width 8 --height 4 --occlusion none --scene-scale 0.5 \
             --bloom-strength 2 --bloom-radius 0.1 --bloom-threshold 0.5",
        );

        assert_eq!((record.width, record.height), (8, 4));
        assert_eq!(
            record.background,
            BackgroundRecord::Color(TySrgbaU8::new(255, 255, 255, 255))
        );
        assert_eq!(record.occlusion, RenderOcclusion::None);
        assert_eq!(record.scene_scale, 0.5);
        assert_eq!(
            record.bloom,
            RenderBloom {
                strength: 2.0,
                radius: 0.1,
                threshold: 0.5,
            }
        );
    }

    #[test]
    fn a_profile_s_sky_reads_its_file() {
        let (_directory, profiles) = beside_a_sky(&[
            ("sun", &file_sky("sky.sky.json", "noon")),
            ("still", &file_sky("sky.sky.json", "still")),
        ]);

        let sky_of = |flags| match try_record_over(&profiles, flags).unwrap().background {
            BackgroundRecord::Sky(sky) => sky,
            other => panic!("{other:?}"),
        };

        let sky = sky_of("--profile sun");
        let SkyBackgroundRecord::Cube { face_width, faces } = &sky.background else {
            panic!("the profile's sky is a cube");
        };
        assert_eq!((*face_width, sky.strength), (2, 0.5));
        assert!((faces.iter().flatten()).all(|&pixel| pixel == TySrgbaU8::new(90, 90, 90, 255)));
        assert_eq!(
            sky.sprites,
            [SkySpriteRecord {
                side: 2,
                pixels: vec![TySrgbaU8::new(200, 100, 50, 255); 4],
                width: 8.0,
                placement: SkySpritePlacement::Light {
                    light_id: U32Id::from_u32(0)
                },
            }]
        );

        let still = sky_of("--profile still");
        assert_eq!(
            still.sprites[0].placement,
            SkySpritePlacement::Rotation {
                rotation: Rotation::Quaternion {
                    value: TyQuaternionF64::IDENTITY
                }
            }
        );
    }

    #[test]
    fn the_flags_stand_over_a_sky_and_a_sky_s_file_must_load() {
        let (directory, profiles) = beside_a_sky(&[
            ("noon", &file_sky("sky.sky.json", "noon")),
            ("lost", &file_sky("lost.sky.json", "noon")),
            ("dusk", &file_sky("sky.sky.json", "dusk")),
            ("broken", &file_sky("sky.sky.json", "broken")),
            (
                "here",
                r##"{ "sky": { "kind": "embedded", "value": { "background": { "kind": "color", "color": "#102030" }, "sprites": [{ "image": "sun.png", "width": 8, "rotation": [0, 0, 0, 1] }] } } }"##,
            ),
        ]);
        let background = |flags: &str| try_record_over(&profiles, flags).unwrap().background;
        let error = |flags: &str| try_record_over(&profiles, flags).unwrap_err().to_string();

        // A flag's sky replaces the profile's whole.
        let file = directory.path().join("sky.sky.json");
        let flags = format!(
            "--profile noon --sky-file {} --sky-key still",
            file.display()
        );
        let BackgroundRecord::Sky(still) = background(&flags) else {
            panic!("`still` is a sky");
        };
        assert_eq!(still.strength, 1.0);

        let BackgroundRecord::Sky(flat) = background("--profile noon --sky-background #102030")
        else {
            panic!("a sky background is a sky");
        };
        assert_eq!(
            flat.background,
            SkyBackgroundRecord::Color(TySrgbaU8::new(16, 32, 48, 255))
        );

        let keyed = error("--profile noon --sky-key still");
        assert!(keyed.contains("needs --sky-file"), "{keyed}");

        // A sky written in place finds its images beside its `.vxlconfig`.
        let BackgroundRecord::Sky(here) = background("--profile here") else {
            panic!("`here` is a sky");
        };
        assert_eq!(
            here.sprites[0].pixels,
            vec![TySrgbaU8::new(200, 100, 50, 255); 4]
        );

        let lost = error("--profile lost");
        let path = directory.path().join("lost.sky.json");
        assert!(
            lost.contains(&format!("the sky file `{}` failed to load", path.display())),
            "{lost}"
        );

        let dusk = error("--profile dusk");
        assert!(
            dusk.contains("has no sky `dusk`, only `broken`, `noon`, `still`"),
            "{dusk}"
        );

        let broken = error("--profile broken");
        assert!(
            broken.contains("has an image `notes.txt` that failed to load as a PNG"),
            "{broken}"
        );
    }

    #[test]
    fn reflections_of_the_sky_without_a_sky_error() {
        let profiles = built_ins_under(&[("mirror", r#"{ "reflections": "sky" }"#)]);
        let message = "the reflections read the sky, and the run sets no sky; give a sky or \
                       --reflections hemisphere";

        let flagged = error_of("--reflections sky");
        assert!(flagged.contains(message), "{flagged}");

        let profiled = try_record_over(&profiles, "--profile mirror")
            .unwrap_err()
            .to_string();
        assert!(profiled.contains(message), "{profiled}");
    }

    #[test]
    fn the_reflections_flag_replaces_the_profile_s() {
        let (_directory, profiles) = beside_a_sky(&[
            ("noon", &file_sky("sky.sky.json", "noon")),
            (
                "dull",
                r#"{ "basedOn": ["noon"], "reflections": "hemisphere" }"#,
            ),
        ]);
        let reflections = |flags| match try_record_over(&profiles, flags).unwrap().background {
            BackgroundRecord::Sky(sky) => sky.reflections,
            other => panic!("{other:?}"),
        };

        assert_eq!(reflections("--profile noon"), RenderReflections::Sky);
        assert_eq!(reflections("--profile dull"), RenderReflections::Hemisphere);
        assert_eq!(
            reflections("--profile dull --reflections sky"),
            RenderReflections::Sky
        );
    }

    #[test]
    fn glow_stacks_over_any_rig_and_a_flag_stands_over_its_elements() {
        let glow = record("--profile glow");
        assert_eq!(view(&glow).name, "hero");
        assert_eq!(glow.lights.len(), 2);
        assert_eq!(
            glow.bloom,
            RenderBloom {
                strength: 1.0,
                ..RenderBloom::default()
            }
        );

        let stacked = record("--profile flat --profile glow --bloom-radius 0.05");
        assert!(matches!(light(&stacked), LightRecord::Directional { .. }));
        assert_eq!(stacked.bloom.strength, 1.0);
        assert_eq!(stacked.bloom.radius, 0.05);
    }

    #[test]
    fn a_bloom_flag_sets_a_bloom_over_the_profile_s_values_then_the_defaults() {
        let profiles = built_ins_under(&[("hot", r#"{ "bloom": { "threshold": 2 } }"#)]);
        let bloom = |flags| try_record_over(&profiles, flags).unwrap().bloom;

        assert_eq!(
            bloom("--profile hot --bloom-strength 3"),
            RenderBloom {
                strength: 3.0,
                radius: 0.03,
                threshold: 2.0,
            }
        );
        assert_eq!(
            bloom("--bloom-radius 0.05"),
            RenderBloom {
                strength: 1.0,
                radius: 0.05,
                threshold: 1.0,
            }
        );
    }

    #[test]
    fn a_profile_stack_and_the_halves_set_the_views_and_the_rig() {
        let stacked = record("--profile front --profile flat");
        assert_eq!(view(&stacked).name, "front");
        assert!(matches!(
            light(&stacked),
            LightRecord::Directional {
                shadow: RenderShadow::None,
                ..
            }
        ));

        let halves =
            record("--views-from turnaround --images-from turnaround --lights-from studio");
        let names: Vec<_> = halves.views.iter().map(|view| view.name.as_str()).collect();
        assert_eq!(names, ["back", "front", "hero", "left", "right"]);
        assert_eq!(halves.lights.len(), 2);

        // A profile that sets a rig alone still takes the default view.
        let rig_alone = record("--profile flat");
        assert_eq!(view(&rig_alone).name, "hero");
    }

    #[test]
    fn review_tiles_hero_and_four_orthographic_sides_under_studio_and_a_bloom() {
        let review = record("--profile review");

        let projections: Vec<_> = review
            .views
            .iter()
            .map(|view| (view.name.as_str(), view.projection))
            .collect();
        let orthographic = ViewProjection::Orthographic {
            scale: FitOrFixed::Fit,
        };
        assert_eq!(
            projections,
            [
                ("back", orthographic),
                ("front", orthographic),
                ("hero", ViewProjection::Perspective { fov: 35.0 }),
                ("right", orthographic),
                ("top", orthographic),
            ]
        );
        assert_eq!(review.lights, record("--lights-from studio").lights);
        assert_eq!(review.bloom, record("--profile glow").bloom);
        assert_eq!(
            try_images("--profile review").unwrap().0,
            [ImageRecord::Sheet {
                name: "review".to_owned(),
                views: owned_names(&["hero", "front", "right", "back", "top"]),
                border_width: 8,
                border_color: TySrgbU8::new(128, 128, 128),
            }]
        );
    }

    #[test]
    fn a_view_a_flag_creates_takes_an_image_until_an_image_flag_takes_over() {
        let close = "--view-orbit close 0 0 fit";

        assert_eq!(
            try_images("").unwrap(),
            (vec![view_image("hero", "hero")], owned_names(&["hero"]))
        );
        assert_eq!(
            try_images(close).unwrap(),
            (vec![view_image("close", "close")], owned_names(&["close"]))
        );
        assert_eq!(
            image_names(&format!("--profile review {close}")),
            ["close", "review"]
        );
        assert_eq!(
            image_names("--profile review --view-orbit hero 225 20 fit"),
            ["review"]
        );

        let (images, views) = try_images(&format!(
            "--views-from review {close} --image overview --image-kind overview sheet \
             --image-views overview hero --image-views overview close"
        ))
        .unwrap();
        assert_eq!(
            images,
            [ImageRecord::Sheet {
                name: "overview".to_owned(),
                views: owned_names(&["hero", "close"]),
                border_width: 8,
                border_color: TySrgbU8::new(128, 128, 128),
            }]
        );
        assert_eq!(views, ["close", "hero"]);

        let error = image_error("--views-from hero --view-orbit far 0 0 fit --image hero");
        assert!(
            error.contains("--view-orbit sets the view `far`, which no image draws"),
            "{error}"
        );

        let error = image_error("--views-from turnaround --profile review --view-fov left 50");
        assert!(
            error.contains("--view-fov sets the view `left`, which no image draws"),
            "{error}"
        );

        let error = image_error("--views-from turnaround");
        assert!(error.contains("sets views and no image"), "{error}");
    }

    #[test]
    fn an_image_takes_the_elements_its_kind_reads() {
        assert_eq!(
            try_images(
                "--profile review --image-border-width review 0 --image-border-color review #102030"
            )
            .unwrap()
            .0,
            [ImageRecord::Sheet {
                name: "review".to_owned(),
                views: owned_names(&["hero", "front", "right", "back", "top"]),
                border_width: 0,
                border_color: TySrgbU8::new(16, 32, 48),
            }]
        );
        assert_eq!(
            try_images("--profile front --image shot --image-view shot front")
                .unwrap()
                .0,
            [view_image("front", "front"), view_image("shot", "front")]
        );

        let error = image_error("--profile hero --image-border-width hero 2");
        assert!(
            error.contains(
                "--image-border-width applies to a sheet image, and image `hero` is a view image"
            ),
            "{error}"
        );

        let error = image_error("--profile review --image-view review hero");
        assert!(
            error.contains("--image-view applies to a view image, and image `review` is a sheet"),
            "{error}"
        );

        let sheet = "--profile hero --image-kind s sheet";
        assert!(image_error(sheet).contains("sheet `s` lists no view"));

        let twice = format!("{sheet} --image-views s hero --image-views s hero");
        assert!(image_error(&twice).contains("lists the view `hero` twice"));

        let error = image_error("--profile hero --image side");
        assert!(
            error.contains("image `side` draws the view `side`, which the run does not set"),
            "{error}"
        );

        assert!(image_error("--profile hero --image a/b").contains("path separator"));
    }

    #[test]
    fn review_renders_each_library_material_s_lightest_shade_brighter_than_its_darkest() {
        let library = &built_in_sdf_doc_config().build.libraries.embedded["materials"].document;
        let names: Vec<_> = library
            .main
            .runtime_state
            .names
            .materials
            .entries()
            .iter()
            .map(|entry| entry.key.clone())
            .collect();
        let count = names.len();

        // Two parts for each material: a box painted the material's darkest
        // default shade, and a box painted its lightest.
        let mut file = serde_json::to_value(library).unwrap();
        let state = &mut file["main"]["runtimeState"];
        state["materials"]
            .as_array_mut()
            .unwrap()
            .extend((0..count).flat_map(|shades| {
                [0, 2].map(|index| json!({ "kind": "shade", "shades": shades, "index": index }))
            }));
        state["shades"] = (0..count)
            .map(|base| json!({ "base": base, "color": "baseColor", "count": 3, "spread": 0.05 }))
            .collect();
        state["shapes3d"] = json!([
            { "kind": "box", "min": [-0.1, 0, -0.1], "max": [0.1, 0.2, 0.1], "round": 0 }
        ]);
        state["steps"] = (0..2 * count)
            .map(|shade| {
                json!({
                    "kind": "add",
                    "name": "block",
                    "shape": 0,
                    "material": { "kind": "material", "material": count + shade },
                })
            })
            .collect();
        let part_names: Vec<_> = names
            .iter()
            .flat_map(|name| [format!("{name}-darkest"), format!("{name}-lightest")])
            .collect();
        state["objects"] = part_names
            .iter()
            .enumerate()
            .map(|(step, name)| json!({ "name": name, "steps": [step] }))
            .collect();
        state["nodes"] = part_names
            .iter()
            .enumerate()
            .map(|(object, name)| {
                json!({
                    "kind": "node",
                    "name": name,
                    "pivot": [0, 0, 0],
                    "offset": [0, 0, 0],
                    "rotation": [],
                    "joint": false,
                    "childObjects": [object],
                    "childNodes": [],
                })
            })
            .collect();
        state["rootNodes"] = (0..2 * count).collect();
        let file: SdfjFile = serde_json::from_value(file).unwrap();
        let model = from_sdfj_file(&file).unwrap();

        let sampling = sample(
            &VoxsmithDependenciesImpl,
            &model,
            &SdfSampleOptions {
                resolution: GridResolution::VoxelSize(0.025),
                frame: VoxelFrame::World,
                flatten: FlattenMode::None,
                record_writes: false,
            },
        )
        .unwrap();
        let main = to_vox_main(&model, &sampling, FillMode::Solid).unwrap();

        // The bloom stays off because a material and its lightest shade glow
        // alike, and their halo hides the shading this test compares. A
        // transparent background marks the model's pixels by their alpha.
        let mut review = record("--profile review --bloom-strength 0 --width 32 --height 32");
        review.background = BackgroundRecord::Color(TySrgbaU8::new(0, 0, 0, 0));
        let views_of = |name: &str| -> Vec<Vec<TySrgbaU8>> {
            let (object_id, _) = main
                .iter_objects()
                .find(|(_, object)| object.name() == name)
                .unwrap();
            render(&VoxsmithDependenciesImpl, &main, &[object_id], &review)
                .unwrap()
                .iter()
                .map(|rendered| rendered.image.pixels().to_vec())
                .collect()
        };
        // A viewer lays a transparent pixel over white.
        let brightness = |pixel: &TySrgbaU8| -> u32 {
            let alpha = pixel.alpha as u32;
            [pixel.red, pixel.green, pixel.blue]
                .iter()
                .map(|&channel| channel as u32 * alpha + 255 * (255 - alpha))
                .sum()
        };

        // Shades at the tonemap's white ceiling render alike.
        for name in &names {
            let darkest_views = views_of(&format!("{name}-darkest"));
            let lightest_views = views_of(&format!("{name}-lightest"));

            for (darkest_pixels, lightest_pixels) in darkest_views.iter().zip(&lightest_views) {
                for (darkest, lightest) in darkest_pixels.iter().zip(lightest_pixels) {
                    if darkest.alpha > 0 && lightest.alpha > 0 {
                        assert!(
                            brightness(lightest) > brightness(darkest),
                            "{name}: {lightest:?} against {darkest:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_posed_view_takes_a_frame_a_position_and_one_rotation() {
        let posed = |rotation: &str| {
            record(&format!(
                "--view-frame cam world --view-position cam 1 -2 3 {rotation}"
            ))
        };

        let expected = |rotation: Rotation| PoseTransform::World {
            position: TyVector3F64::new(1.0, -2.0, 3.0),
            rotation,
        };

        assert_eq!(
            view(&posed("--view-quaternion cam 0 0 0 1")).transform,
            expected(Rotation::Quaternion {
                value: TyQuaternionF64::IDENTITY
            })
        );
        assert_eq!(
            view(&posed("--view-euler cam 0 -90 0")).transform,
            expected(Rotation::Euler {
                value: TyVector3F64::new(0.0, -90.0, 0.0),
                unit: TyAngleUnit::Degrees,
            })
        );
        assert_eq!(
            view(&posed("--view-look-at cam 0 0 0")).transform,
            expected(Rotation::LookAt {
                target: Some(TyVector3F64::ZERO)
            })
        );
        assert_eq!(
            view(&posed("--view-angles cam 45 -10")).transform,
            expected(Rotation::Angles {
                azimuth: 45.0,
                elevation: -10.0,
            })
        );

        let subject =
            record("--view-frame cam subject --view-position cam 0 0 5 --view-look-at cam 0 0 0");
        assert!(matches!(
            view(&subject).transform,
            PoseTransform::Subject { .. }
        ));

        let lacking = error_of("--view-frame cam world");
        assert!(
            lacking.contains("view `cam`'s transform lacks --view-position and a rotation flag"),
            "{lacking}"
        );
        assert!(!lacking.contains("--view-orbit alone"), "{lacking}");

        let camera =
            error_of("--view-frame cam camera --view-position cam 0 0 0 --view-angles cam 0 0");
        assert!(
            camera.contains("a view's frame is world, subject, or node"),
            "{camera}"
        );

        let twice = error_of(
            "--view-frame cam world --view-position cam 0 0 0 --view-angles cam 0 0 \
             --view-euler cam 0 0 0",
        );
        assert!(
            twice.contains("sets view `cam`'s rotation, which is set already"),
            "{twice}"
        );

        let unnormalized = error_of("--view-quaternion cam 1 1 0 0");
        assert!(unnormalized.contains("unit quaternion"), "{unnormalized}");
    }

    #[test]
    fn an_orbit_sets_the_whole_transform() {
        let fit = record("--view-orbit cam 10 20 fit");
        assert_eq!(
            view(&fit).transform,
            PoseTransform::Orbit {
                azimuth: 10.0,
                elevation: 20.0,
                distance: FitOrFixed::Fit,
                center: None,
            }
        );

        let fixed = record("--view-orbit cam -10 20 5");
        assert!(matches!(
            view(&fixed).transform,
            PoseTransform::Orbit {
                distance: FitOrFixed::Fixed(distance),
                ..
            } if distance == 5.0
        ));

        let clash = error_of("--view-orbit cam 0 0 fit --view-frame cam world");
        assert!(
            clash.contains("sets view `cam`'s transform, which"),
            "{clash}"
        );

        let near = error_of("--view-orbit cam 0 0 near");
        assert!(near.contains("`fit` or a positive number"), "{near}");

        let centered = record("--view-orbit cam 30 20 0.3 --view-look-at cam 0 0.12 0");
        assert_eq!(
            view(&centered).transform,
            PoseTransform::Orbit {
                azimuth: 30.0,
                elevation: 20.0,
                distance: FitOrFixed::Fixed(0.3),
                center: Some(TyVector3F64::new(0.0, 0.12, 0.0)),
            }
        );

        let turned = error_of("--view-orbit cam 0 0 fit --view-euler cam 0 0 0");
        assert!(
            turned.contains("or a rotation flag besides --view-look-at sets already"),
            "{turned}"
        );
    }

    #[test]
    fn a_node_frame_takes_a_path_and_another_frame_refuses_one() {
        let riding = record(
            "--view-frame cam node --view-node cam player/head --view-position cam 0 1 5 \
             --view-look-at cam 0 1 0",
        );
        assert_eq!(
            view(&riding).transform,
            PoseTransform::Node {
                path: "player/head".to_owned(),
                position: TyVector3F64::new(0.0, 1.0, 5.0),
                rotation: Rotation::LookAt {
                    target: Some(TyVector3F64::new(0.0, 1.0, 0.0)),
                },
            }
        );

        let pathless =
            error_of("--view-frame cam node --view-position cam 0 0 0 --view-angles cam 0 0");
        assert!(
            pathless.contains("view `cam`'s frame is node, and its transform lacks --view-node"),
            "{pathless}"
        );

        let misframed = error_of(
            "--view-frame cam world --view-node cam player --view-position cam 0 0 0 \
             --view-angles cam 0 0",
        );
        assert!(
            misframed.contains(
                "view `cam` reads the node path `player`, which applies under the node frame, \
                 and its frame is world"
            ),
            "{misframed}"
        );

        // A path poses the view, so it clashes with an orbit and, alone, lacks
        // the rest of the pose.
        let orbited = error_of("--view-orbit cam 0 0 fit --view-node cam player");
        assert!(
            orbited.contains("sets view `cam`'s transform, which"),
            "{orbited}"
        );

        let alone = error_of("--profile hero --view-node hero player");
        assert!(
            alone.contains(
                "view `hero`'s transform lacks --view-frame and --view-position and a rotation \
                 flag"
            ),
            "{alone}"
        );
        assert!(
            alone.contains("; --view-orbit alone re-aims the profile's view"),
            "{alone}"
        );

        let sun = record(
            "--light 0 directional --light-frame 0 node --light-node 0 lamp --light-angles 0 0 90",
        );
        assert!(matches!(
            light(&sun),
            LightRecord::Directional {
                transform: RotationTransform::Node { path, .. },
                ..
            } if path == "lamp"
        ));

        let lamp = record(
            "--light 0 point --light-frame 0 node --light-node 0 lamp --light-position 0 0 1 0",
        );
        assert!(matches!(
            light(&lamp),
            LightRecord::Point {
                transform: PositionTransform::Node { path, position },
                ..
            } if path == "lamp" && *position == TyVector3F64::Y
        ));

        let error = error_of("--light 0 point --light-frame 0 node --light-position 0 0 0 0");
        assert!(
            error.contains("light 0's frame is node, and its transform lacks --light-node"),
            "{error}"
        );

        let error = error_of(
            "--light 0 directional --light-frame 0 camera --light-node 0 lamp --light-angles 0 0 0",
        );
        assert!(
            error.contains(
                "light 0 reads the node path `lamp`, which applies under the node frame, and \
                 its frame is camera"
            ),
            "{error}"
        );

        let error = error_of("--light 0 hemisphere --light-node 0 lamp");
        assert!(
            error.contains("--light-node applies to a directional, point, or spot light"),
            "{error}"
        );
    }

    #[test]
    fn the_projection_reads_one_length() {
        let wide = record("--profile hero --view-fov hero 50");
        assert_eq!(
            view(&wide).projection,
            ViewProjection::Perspective { fov: 50.0 }
        );

        let plan = record("--profile top --view-projection top orthographic --view-scale top 12");
        assert_eq!(
            view(&plan).projection,
            ViewProjection::Orthographic {
                scale: FitOrFixed::Fixed(12.0)
            }
        );

        let fit = record("--profile top --view-projection top orthographic");
        assert_eq!(
            view(&fit).projection,
            ViewProjection::Orthographic {
                scale: FitOrFixed::Fit
            }
        );

        let error = error_of("--profile top --view-scale top 12");
        assert!(
            error.contains(
                "--view-scale applies under orthographic, and view `top`'s projection is \
                 perspective"
            ),
            "{error}"
        );

        let error = error_of("--profile top --view-projection top orthographic --view-fov top 50");
        assert!(
            error.contains(
                "--view-fov applies under perspective, and view `top`'s projection is orthographic"
            ),
            "{error}"
        );

        let error = error_of("--profile hero --view-fov hero 180");
        assert!(error.contains("less than 180"), "{error}");
    }

    #[test]
    fn a_projection_flag_keeps_the_profile_s_length_unless_it_changes_the_kind() {
        let profiles = built_ins_under(&[(
            "plan",
            r#"{ "views": { "plan": { "transform": { "kind": "orbit", "azimuth": 0, "elevation": 90 }, "projection": { "kind": "orthographic", "scale": 2 } } }, "images": { "plan": { "kind": "view" } } }"#,
        )]);
        let projection = |flags: &str| {
            let record = try_record_over(&profiles, &format!("--profile plan {flags}")).unwrap();
            view(&record).projection
        };
        let fixed = |scale| ViewProjection::Orthographic {
            scale: FitOrFixed::Fixed(scale),
        };

        assert_eq!(projection(""), fixed(2.0));
        assert_eq!(
            projection("--view-projection plan orthographic"),
            fixed(2.0)
        );
        assert_eq!(projection("--view-scale plan 3"), fixed(3.0));
        assert_eq!(
            projection("--view-projection plan perspective"),
            ViewProjection::Perspective { fov: 35.0 }
        );
        assert_eq!(
            projection("--view-projection plan perspective --view-fov plan 50"),
            ViewProjection::Perspective { fov: 50.0 }
        );

        let error = try_record_over(&profiles, "--profile plan --view-fov plan 50")
            .unwrap_err()
            .to_string();
        assert!(
            error.contains(
                "--view-fov applies under perspective, and view `plan`'s projection is orthographic"
            ),
            "{error}"
        );
    }

    #[test]
    fn an_image_kind_flag_keeps_the_profile_s_elements_unless_it_changes_the_kind() {
        let review = ImageRecord::Sheet {
            name: "review".to_owned(),
            views: owned_names(&["hero", "front", "right", "back", "top"]),
            border_width: 8,
            border_color: TySrgbU8::new(128, 128, 128),
        };

        assert_eq!(
            try_images("--profile review --image-kind review sheet")
                .unwrap()
                .0,
            [review]
        );
        assert_eq!(
            try_images("--profile review --image-kind review view --image-view review front")
                .unwrap(),
            (vec![view_image("review", "front")], owned_names(&["front"]))
        );
        assert_eq!(
            try_images("--profile hero --image-kind hero sheet --image-views hero hero")
                .unwrap()
                .0,
            [ImageRecord::Sheet {
                name: "hero".to_owned(),
                views: owned_names(&["hero"]),
                border_width: 8,
                border_color: TySrgbU8::new(128, 128, 128),
            }]
        );

        let error = image_error("--profile review --image-kind review view");
        assert!(
            error.contains("image `review` draws the view `review`, which the run does not set"),
            "{error}"
        );
    }

    #[test]
    fn a_select_unions_its_globs_and_a_flag_stands_over_the_profile_s() {
        let profiles = built_ins_under(&[(
            "house",
            r#"{ "views": { "cam": { "transform": { "kind": "orbit", "azimuth": 0, "elevation": 0 }, "select": ["house/**"] } }, "images": { "cam": { "kind": "view" } } }"#,
        )]);

        let from_profile = try_record_over(&profiles, "--profile house").unwrap();
        assert_eq!(view(&from_profile).select, ["house/**"]);

        let from_flags = try_record_over(
            &profiles,
            "--profile house --view-select cam barn/** --view-select cam silo",
        )
        .unwrap();
        assert_eq!(view(&from_flags).select, ["barn/**", "silo"]);
    }

    #[test]
    fn a_view_needs_a_transform_and_its_image_a_file_safe_name() {
        let error = error_of("--view-fov cam 50");
        assert!(error.contains("view `cam` has no transform"), "{error}");

        // An empty name cannot ride the whitespace-separated flags.
        let error =
            ObjectRender::try_parse_from(["render", "m.voxj", "--view-orbit", "", "0", "0", "fit"])
                .unwrap()
                .record(
                    &ProfileSet::layered(built_in_render_profiles(), []),
                    &DependenciesImpl,
                )
                .unwrap_err()
                .to_string();
        assert!(error.contains("gives an image an empty name"), "{error}");

        let error = error_of("--view-orbit a/b 0 0 fit");
        assert!(error.contains("path separator"), "{error}");

        let profiles = built_ins_under(&[
            (
                "nested",
                r#"{ "images": { "a/b": { "kind": "view", "view": "hero" } } }"#,
            ),
            ("bad", r#"{ "basedOn": ["nested"] }"#),
        ]);
        let error = try_record_over(&profiles, "--profile bad")
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("the profile `nested` names the image `a/b`"),
            "{error}"
        );
    }

    #[test]
    fn the_light_flags_declare_a_rig_of_each_kind() {
        let sun = record(
            "--light 0 directional --light-frame 0 camera --light-angles 0 -30 30 \
             --light-shadow 0 per-face --light-color 0 #FF0000 --light-strength 0 2",
        );
        let LightRecord::Directional {
            transform,
            shadow,
            color,
            strength,
        } = light(&sun)
        else {
            panic!("a directional light");
        };
        assert_eq!(
            *transform,
            RotationTransform::Camera {
                rotation: Rotation::Angles {
                    azimuth: -30.0,
                    elevation: 30.0,
                }
            }
        );
        assert_eq!(*shadow, RenderShadow::PerFace);
        assert!(same_color(*color, TyLinSrgbF64::new(1.0, 0.0, 0.0)));
        assert_eq!(*strength, 2.0);

        let lamp = record("--light 0 point --light-orbit 0 0 45 4 --light-range 0 10");
        let LightRecord::Point {
            transform,
            shadow,
            color,
            strength,
            range,
        } = light(&lamp)
        else {
            panic!("a point light");
        };
        assert_eq!(
            *transform,
            PositionTransform::Orbit {
                azimuth: 0.0,
                elevation: 45.0,
                distance: 4.0,
            }
        );
        assert_eq!(*shadow, RenderShadow::PerCorner);
        assert!(same_color(*color, TyLinSrgbF64::new(1.0, 1.0, 1.0)));
        assert_eq!(*strength, 1.0);
        assert_eq!(*range, Some(10.0));

        let posed = record("--light 0 point --light-frame 0 subject --light-position 0 1 2 3");
        assert!(matches!(
            light(&posed),
            LightRecord::Point {
                transform: PositionTransform::Subject { position },
                range: None,
                ..
            } if *position == TyVector3F64::new(1.0, 2.0, 3.0)
        ));

        let sky = record(
            "--light 0 hemisphere --light-sky 0 #000000 --light-ground 0 #FFFFFF \
             --light-strength 0 0.5",
        );
        let LightRecord::Hemisphere {
            sky,
            ground,
            strength,
        } = light(&sky)
        else {
            panic!("a hemisphere light");
        };
        assert!(same_color(*sky, TyLinSrgbF64::new(0.0, 0.0, 0.0)));
        assert!(same_color(*ground, TyLinSrgbF64::new(1.0, 1.0, 1.0)));
        assert_eq!(*strength, 0.5);
    }

    #[test]
    fn a_spot_light_takes_a_pose_a_cone_and_a_range() {
        let headlight = record(
            "--light 0 spot --light-frame 0 camera --light-position 0 0 0 0 --light-angles 0 0 0 \
             --light-cone 0 10 30 --light-range 0 5",
        );
        let LightRecord::Spot {
            transform,
            shadow,
            color,
            strength,
            range,
            inner_cone,
            outer_cone,
        } = light(&headlight)
        else {
            panic!("a spot light");
        };
        assert_eq!(
            *transform,
            SpotTransform::Camera {
                position: TyVector3F64::ZERO,
                rotation: Rotation::Angles {
                    azimuth: 0.0,
                    elevation: 0.0,
                },
            }
        );
        assert_eq!(*shadow, RenderShadow::PerCorner);
        assert!(same_color(*color, TyLinSrgbF64::new(1.0, 1.0, 1.0)));
        assert_eq!(*strength, 1.0);
        assert_eq!(*range, Some(5.0));
        assert_eq!((*inner_cone, *outer_cone), (10.0, 30.0));

        // An orbit faces the center. The cone defaults to glTF's.
        let orbited = record("--light 0 spot --light-orbit 0 0 45 4");
        assert!(matches!(
            light(&orbited),
            LightRecord::Spot {
                transform: SpotTransform::Orbit {
                    azimuth: 0.0,
                    elevation: 45.0,
                    distance: 4.0,
                },
                range: None,
                inner_cone: 0.0,
                outer_cone: 45.0,
                ..
            }
        ));

        let riding = record(
            "--light 0 spot --light-frame 0 node --light-node 0 lamp --light-position 0 0 1 0 \
             --light-look-at 0 0 0 0",
        );
        assert!(matches!(
            light(&riding),
            LightRecord::Spot {
                transform: SpotTransform::Node { path, .. },
                ..
            } if path == "lamp"
        ));

        // A profile's cone angles fill in one at a time.
        let profiles = built_ins_under(&[(
            "lamp",
            r#"{ "lights": [{ "kind": "spot", "transform": { "kind": "orbit", "azimuth": 0, "elevation": 60, "distance": 3 }, "outerCone": 60 }] }"#,
        )]);
        let widened = try_record_over(&profiles, "--profile lamp").unwrap();
        assert!(matches!(
            light(&widened),
            LightRecord::Spot {
                inner_cone: 0.0,
                outer_cone: 60.0,
                ..
            }
        ));
        let flagged = try_record_over(&profiles, "--profile lamp --light-cone 0 20 25").unwrap();
        assert!(matches!(
            light(&flagged),
            LightRecord::Spot {
                inner_cone: 20.0,
                outer_cone: 25.0,
                ..
            }
        ));

        let error = error_of("--light 0 spot --light-frame 0 world");
        assert!(
            error.contains(
                "light 0's transform lacks --light-position and a rotation flag; a posed spot \
                 light takes --light-frame, --light-position, and a rotation flag"
            ),
            "{error}"
        );

        let error = error_of("--light 0 spot");
        assert!(
            error.contains("light 0 has no transform; give it --light-orbit"),
            "{error}"
        );

        let error = error_of("--light 0 spot --light-orbit 0 0 0 1 --light-angles 0 0 0");
        assert!(error.contains("sets light 0's transform, which"), "{error}");

        let error = error_of("--light 0 point --light-cone 0 0 45");
        assert!(
            error.contains("--light-cone applies to a spot light, and light 0 is point"),
            "{error}"
        );

        let cone = |inner: &str, outer: &str| {
            error_of(&format!(
                "--light 0 spot --light-orbit 0 0 0 1 --light-cone 0 {inner} {outer}"
            ))
        };
        let reversed = cone("40", "30");
        assert!(
            reversed.contains(
                "light 0's cone runs from 40 to 30 degrees, and the inner angle is below the \
                 outer, which is at most 90"
            ),
            "{reversed}"
        );
        assert!(cone("30", "30").contains("runs from 30 to 30"));
        assert!(cone("0", "91").contains("runs from 0 to 91"));
    }

    #[test]
    fn a_light_declaration_replaces_the_rig_and_an_index_flag_fills_it() {
        let replaced = record("--profile studio --light 0 hemisphere");
        assert!(matches!(light(&replaced), LightRecord::Hemisphere { .. }));

        let filled = record("--light-shadow 0 none --lights-from studio");
        assert!(matches!(
            &filled.lights.as_slice()[0],
            LightRecord::Directional {
                shadow: RenderShadow::None,
                ..
            }
        ));

        // With no rig the default one takes the index flags.
        let default = record("--light-strength 1 2");
        assert!(matches!(
            &default.lights.as_slice()[1],
            LightRecord::Hemisphere { strength, .. } if *strength == 2.0
        ));

        let error = error_of("--light 1 point");
        assert!(
            error.contains("declares light 1 but not light 0"),
            "{error}"
        );

        let error = error_of("--light 0 point --light 0 hemisphere");
        assert!(error.contains("declares light 0 twice"), "{error}");

        let error = error_of("--light-shadow 5 none");
        assert!(error.contains("the rig holds lights 0 to 1"), "{error}");
    }

    #[test]
    fn an_empty_rig_renders_no_light_until_a_declaration_replaces_it() {
        assert!(
            record("--profile turnaround --profile dark")
                .lights
                .is_empty()
        );
        assert!(record("--lights-from dark").lights.is_empty());

        let declared = record("--profile dark --light 0 hemisphere");
        assert!(matches!(light(&declared), LightRecord::Hemisphere { .. }));

        let error = error_of("--lights-from dark --light-strength 0 2");
        assert!(error.contains("the rig holds no lights"), "{error}");

        // A config can replace `studio` with a profile that sets no rig.
        let profiles = built_ins_under(&[("studio", r#"{ "description": "No rig" }"#)]);
        let error = try_record_over(&profiles, "").unwrap_err().to_string();
        assert!(
            error.contains("the run sets no rig, and the default profile `studio` sets none"),
            "{error}"
        );
    }

    #[test]
    fn a_light_takes_the_elements_its_kind_reads() {
        let error = error_of("--light 0 directional --light-range 0 1");
        assert!(
            error.contains(
                "--light-range applies to a point or spot light, and light 0 is directional"
            ),
            "{error}"
        );

        let error = error_of("--light 0 hemisphere --light-color 0 #FFFFFF");
        assert!(
            error.contains("applies to a directional, point, or spot light"),
            "{error}"
        );

        let error = error_of("--light 0 point --light-angles 0 0 0");
        assert!(
            error.contains("applies to a directional or spot light"),
            "{error}"
        );

        let error = error_of("--light 0 point --light-sky 0 #FFFFFF");
        assert!(error.contains("applies to a hemisphere light"), "{error}");

        let error = error_of("--light 0 directional --light-frame 0 subject --light-angles 0 0 0");
        assert!(
            error.contains("a directional light's frame is world, camera, or node"),
            "{error}"
        );

        let error = error_of("--light 0 directional");
        assert!(error.contains("light 0 has no transform"), "{error}");

        let error = error_of("--light 0 point --light-frame 0 world");
        assert!(error.contains("lacks --light-position"), "{error}");

        let error = error_of("--light 0 point --light-orbit 0 0 0 1 --light-position 0 0 0 0");
        assert!(error.contains("sets light 0's transform, which"), "{error}");

        let error = error_of(
            "--light 0 point --light-orbit 0 0 0 1 --light-strength 0 1 --light-strength 0 2",
        );
        assert!(
            error.contains("sets light 0's strength, which is set already"),
            "{error}"
        );
    }

    #[test]
    fn the_only_image_or_the_only_sheet_takes_the_stem_and_the_rest_write_under_their_names() {
        let output = Path::new("out/model.png");

        let sheet = |name: &str| ImageRecord::Sheet {
            name: name.to_owned(),
            views: owned_names(&["hero"]),
            border_width: 8,
            border_color: TySrgbU8::new(128, 128, 128),
        };

        assert_eq!(
            image_outputs(output, &[view_image("close", "close")]),
            [PathBuf::from("out/model.png")]
        );
        assert_eq!(
            image_outputs(output, &[view_image("close", "close"), sheet("review")]),
            [
                PathBuf::from("out/model-close.png"),
                PathBuf::from("out/model.png")
            ]
        );
        assert_eq!(
            image_outputs(
                output,
                &[view_image("close", "close"), view_image("far", "far")]
            ),
            [
                PathBuf::from("out/model-close.png"),
                PathBuf::from("out/model-far.png")
            ]
        );
        assert_eq!(
            image_outputs(output, &[sheet("overview"), sheet("review")]),
            [
                PathBuf::from("out/model-overview.png"),
                PathBuf::from("out/model-review.png")
            ]
        );
        assert_eq!(
            image_outputs(
                Path::new("out/model-wave.mp4"),
                &[view_image("close", "close"), view_image("far", "far")]
            ),
            [
                PathBuf::from("out/model-wave-close.mp4"),
                PathBuf::from("out/model-wave-far.mp4")
            ]
        );
    }

    /// Where the run `flags` sends its images over `profiles` and how it
    /// poses the model, or the error they raise.
    fn try_output_over(
        profiles: &ProfileSet<RenderProfile>,
        flags: &str,
    ) -> Result<(OutputKind, Posing)> {
        let (_, _, to, posing, _) = parse(flags).record(profiles, &DependenciesImpl)?;

        Ok((to, posing))
    }

    /// The path one image of the run `flags` parse into writes over
    /// `profiles`, or the error they raise.
    fn file_output_over(
        profiles: &ProfileSet<RenderProfile>,
        flags: &str,
    ) -> Result<Option<PathBuf>> {
        let (to, posing) = try_output_over(profiles, flags)?;

        parse(flags).file_output(to, &posing)
    }

    /// The path one image of the run `flags` parse into writes over the
    /// built-ins, or the error they raise.
    fn file_output(flags: &str) -> Result<Option<PathBuf>> {
        file_output_over(&ProfileSet::layered(built_in_render_profiles(), []), flags)
    }

    #[test]
    fn the_output_defaults_to_the_terminal_and_png_writes_beside_the_input() {
        assert_eq!(file_output("").unwrap(), None);
        assert_eq!(file_output("--to terminal").unwrap(), None);
        assert_eq!(
            file_output("--to png").unwrap(),
            Some(PathBuf::from("model.png"))
        );
        assert_eq!(
            file_output("--to png --file-stem shot").unwrap(),
            Some(PathBuf::from("shot.png"))
        );

        let error = file_output("--file-stem shot").unwrap_err().to_string();
        assert!(
            error.contains(
                "--file-stem names the written files, and the output is the terminal; give --to \
                 png"
            ),
            "{error}"
        );

        for stem in ["--file-stem=", "--file-stem a/b"] {
            let error = file_output(&format!("--to png {stem}"))
                .unwrap_err()
                .to_string();
            assert!(
                error.contains("is empty or holds a path separator"),
                "{error}"
            );
        }
    }

    #[test]
    fn a_posed_stem_follows_the_input_s_with_the_clip_and_a_still_s_time() {
        assert_eq!(
            file_output("--to png --still wave 0.150").unwrap(),
            Some(PathBuf::from("model-wave-0.15.png"))
        );
        assert_eq!(
            file_output("--to png --filmstrip wave 6").unwrap(),
            Some(PathBuf::from("model-wave.png"))
        );
        assert_eq!(
            file_output("--to png --filmstrip wave 6 --file-stem shot").unwrap(),
            Some(PathBuf::from("shot.png"))
        );
        assert_eq!(
            file_output("--to mp4 --play wave 30").unwrap(),
            Some(PathBuf::from("model-wave.mp4"))
        );
        assert_eq!(
            file_output("--to mp4 --play wave 30 --file-stem shot").unwrap(),
            Some(PathBuf::from("shot.mp4"))
        );
    }

    #[test]
    fn a_still_takes_a_time_a_filmstrip_2_frames_or_more_and_a_play_a_frame_rate() {
        assert_eq!(parse("").pose_flag().unwrap(), None);
        assert_eq!(
            parse("--still wave 0.5").pose_flag().unwrap(),
            Some((
                Posing::Still {
                    clip: "wave".to_owned(),
                    time: 0.5
                },
                "--still"
            ))
        );
        assert_eq!(
            parse("--filmstrip wave 2").pose_flag().unwrap(),
            Some((
                Posing::Filmstrip {
                    clip: "wave".to_owned(),
                    frames: NonZeroU32::new(2).unwrap()
                },
                "--filmstrip"
            ))
        );
        assert_eq!(
            parse("--play wave 24").pose_flag().unwrap(),
            Some((
                Posing::Play {
                    clip: "wave".to_owned(),
                    fps: NonZeroU32::new(24).unwrap()
                },
                "--play"
            ))
        );

        let error = |flags: &str| parse(flags).pose_flag().unwrap_err().to_string();

        assert!(error("--filmstrip wave six").contains("2 frames or more, not `six`"));
        assert!(error("--play wave fast").contains("per second or more, not `fast`"));
        assert!(
            error("--still wave soon").contains("finite time of 0 seconds or more, not `soon`")
        );

        let parse_error = |flags: &str| {
            let argv = format!("render model.voxj {flags}");

            ObjectRender::try_parse_from(argv.split_whitespace())
                .unwrap_err()
                .to_string()
        };

        assert!(parse_error("--still wave 0 --filmstrip wave 4").contains("cannot be used with"));
        assert!(parse_error("--still wave 0 --still wave 1").contains("cannot be used multiple"));
        assert!(parse_error("--play wave 30 --filmstrip wave 4").contains("cannot be used with"));
        assert!(parse_error("--play wave 30 --still wave 1").contains("cannot be used with"));
    }

    #[test]
    fn a_pose_flag_and_a_profile_s_pose_share_one_check() {
        for (flags, pose, message) in [
            (
                "--filmstrip wave 1",
                r#"{ "kind": "filmstrip", "clip": "wave", "frames": 1 }"#,
                "a filmstrip takes 2 frames or more, not `1`",
            ),
            (
                "--play wave 0",
                r#"{ "kind": "play", "clip": "wave", "fps": 0 }"#,
                "a play pose takes 1 frame per second or more, not `0`",
            ),
            (
                "--still wave -1",
                r#"{ "kind": "still", "clip": "wave", "seconds": -1 }"#,
                "a still pose takes a finite time of 0 seconds or more, not `-1`",
            ),
        ] {
            let flag = flags.split_whitespace().next().unwrap();
            let error = parse(flags).pose_flag().unwrap_err().to_string();
            assert!(error.contains(&format!("{flag}: {message}")), "{error}");

            let error = serde_json::from_str::<PoseEntry>(pose)
                .unwrap_err()
                .to_string();
            assert!(error.contains(message), "{error}");
        }
    }

    #[test]
    fn a_pose_s_errors_report_the_flag_or_profile_that_set_it() {
        let profiles = built_ins_under(&[
            (
                "breathing",
                r#"{ "pose": { "kind": "still", "clip": "breathe", "seconds": 0 } }"#,
            ),
            (
                "dragon-shot",
                r#"{ "basedOn": ["breathing"], "width": 64 }"#,
            ),
        ]);
        let clipless: VoxMain = VoxMain::default();
        let error = |flags: &str| {
            let (.., posing, pose_origin) =
                parse(flags).record(&profiles, &DependenciesImpl).unwrap();

            (posing.poses(&pose_origin, &clipless))
                .unwrap_err()
                .to_string()
        };

        let based = error("--profile dragon-shot");
        assert!(
            based.contains(
                "the profile `breathing` poses the clip `breathe`, and the document holds no clip"
            ),
            "{based}"
        );

        let flagged = error("--profile dragon-shot --still breathe 0");
        assert!(
            flagged.contains("--still poses the clip `breathe`"),
            "{flagged}"
        );
    }

    #[test]
    fn an_mp4_takes_a_play_pose_and_a_play_pose_takes_an_mp4() {
        let error = |flags: &str| file_output(flags).unwrap_err().to_string();

        for (flags, pose) in [
            ("--to mp4", "no pose"),
            ("--to mp4 --filmstrip wave 4", "a filmstrip pose"),
            ("--to mp4 --still wave 1", "a still pose"),
        ] {
            let error = error(flags);
            assert!(
                error.contains(&format!(
                    "an MP4 takes a play pose, and the run sets {pose}; give --play <clip> <fps>"
                )),
                "{error}"
            );
        }

        for (flags, to) in [
            ("--play wave 30", "terminal"),
            ("--play wave 30 --to png", "png"),
        ] {
            let error = error(flags);
            assert!(
                error.contains(&format!(
                    "a play pose writes MP4s, and the output is `{to}`; give --to mp4"
                )),
                "{error}"
            );
        }
    }

    #[test]
    fn a_profile_sets_the_output_and_the_pose_and_a_flag_replaces_them_whole() {
        let profiles = built_ins_under(&[
            (
                "video",
                r#"{ "to": "mp4", "pose": { "kind": "play", "clip": "wave", "fps": 24 } }"#,
            ),
            (
                "strip",
                r#"{ "pose": { "kind": "filmstrip", "clip": "wave", "frames": 6 } }"#,
            ),
        ]);
        let output = |flags: &str| try_output_over(&profiles, flags).unwrap();
        let play = |clip: &str, fps| Posing::Play {
            clip: clip.to_owned(),
            fps: NonZeroU32::new(fps).unwrap(),
        };

        assert_eq!(
            output("--profile video"),
            (OutputKind::Mp4, play("wave", 24))
        );
        assert_eq!(
            output("--profile video --play walk 30"),
            (OutputKind::Mp4, play("walk", 30))
        );
        assert_eq!(
            output("--profile video --to png --still wave 1"),
            (
                OutputKind::Png,
                Posing::Still {
                    clip: "wave".to_owned(),
                    time: 1.0
                }
            )
        );
        assert_eq!(
            file_output_over(&profiles, "--profile strip --to png").unwrap(),
            Some(PathBuf::from("model-wave.png"))
        );

        let error = |flags: &str| try_output_over(&profiles, flags).unwrap_err().to_string();

        let still = error("--profile video --still wave 1");
        assert!(
            still.contains(
                "an MP4 takes a play pose, and the run sets a still pose; give --to png or \
                 --to terminal"
            ),
            "{still}"
        );

        let png = error("--profile video --to png");
        assert!(
            png.contains(
                "a play pose writes MP4s, and the output is `png`; give --still <clip> \
                 <seconds> or --filmstrip <clip> <frames>"
            ),
            "{png}"
        );
    }

    #[test]
    fn a_rotate_rotates_the_matched_nodes_in_flag_order() {
        let mut main: VoxMain = VoxMain::default();
        let node = |name: &str| VoxHierarchyNode {
            name: name.to_owned(),
            ..VoxHierarchyNode::default()
        };
        let model_id = main.retain_hierarchy_node(node("model")).unwrap();
        let arm_id = main.retain_hierarchy_node(node("arm")).unwrap();
        main.set_hierarchy_node_children(model_id, vec![arm_id], Vec::new())
            .unwrap();
        main.push_root_hierarchy_node_id(model_id).unwrap();

        let command = parse("--rotate arm z 90 --rotate arm x 90");
        apply_rotations(&mut main, &command.rotations().unwrap()).unwrap();

        // The rotation about z carries +x onto +y, and the rotation about x
        // then carries +y onto +z.
        let arm = main.hierarchy_node(arm_id).unwrap();
        assert!((arm.transform.rotation * TyVector3F64::X).abs_diff_eq(TyVector3F64::Z, 1e-12));
        assert_eq!(
            main.hierarchy_node(model_id).unwrap().transform.rotation,
            TyQuaternionF64::IDENTITY
        );

        let mut rotate_error = |flags: &str| {
            parse(flags)
                .rotations()
                .and_then(|rotations| apply_rotations(&mut main, &rotations))
                .unwrap_err()
                .to_string()
        };
        assert_eq!(
            rotate_error("--rotate leg x 10"),
            "error: --rotate `leg` matches no node\n"
        );
        assert!(rotate_error("--rotate arm w 10").starts_with("error: --rotate: "));
        assert_eq!(
            rotate_error("--rotate arm x inf"),
            "error: --rotate takes a finite number, not `inf`\n"
        );
    }

    #[test]
    fn the_camera_line_pastes_back_as_flags() {
        let view = RenderView {
            pose: TyPoseF64::new(TyVector3F64::new(1.0, 2.5, -3.0), TyQuaternionF64::IDENTITY),
            projection: RenderProjection::from_fov(1.0, 1, 1).unwrap(),
        };

        assert_eq!(
            camera_line("hero", &view),
            "--view-frame hero world --view-position hero 1 2.5 -3 --view-quaternion hero 0 0 0 \
             1\n"
        );
    }
}
