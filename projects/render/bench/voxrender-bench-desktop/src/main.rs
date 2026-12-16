//! voxrender-bench's box view as a desktop app. A subcommand draws or checks
//! one view of a scene with no window, shows a gallery of models in one, or
//! writes a model's baked file.

use clap::{ArgAction, Args, CommandFactory, FromArgMatches, Parser, Subcommand, value_parser};
use png::{BitDepth, ColorType, Encoder, SrgbRenderingIntent};
use std::{
    env,
    fs::{self, File},
    io::BufWriter,
    path::{Path, PathBuf},
    process,
    result::Result as StdResult,
};
use ty_math::TyVector3F64;
use voxrender::{RenderBloom, RenderScene, RenderSky};
use voxrender_bench::{
    Error as BenchError,
    cli::{
        BenchApp, DesktopGallery, DesktopView, DrawArgs, LampArgs, LookArgs, SkyArgs,
        parse_bench_line,
    },
    look_from, retain_headset_views, shape_view,
};
use voxrender_bench_config::BenchConfig;
use voxrender_wgpu::{
    BoxView, Gpu, ModelBake, ModelView, TileScene, ViewOptions,
    checks::{lit_check, move_check, view_check},
    fixtures::{BenchMotion, bench_scene},
    model_scene, view_image,
};
use wgpu::{Instance, TextureFormat};

// Internal API

mod error;
mod gallery_keys;
mod gallery_window;
mod open_gpu;
mod profile_command;
mod profile_list;
mod profile_verb;
mod result;
mod stand_command;
mod window_blit;

pub(crate) use error::*;
pub(crate) use gallery_keys::*;
pub(crate) use gallery_window::*;
pub(crate) use open_gpu::*;
pub(crate) use profile_command::*;
pub(crate) use profile_list::*;
pub(crate) use profile_verb::*;
pub(crate) use result::*;
pub(crate) use stand_command::*;
pub(crate) use window_blit::*;

/// Draws and checks voxrender-bench's box view.
#[derive(Clone, Debug, Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Clone, Debug, Subcommand)]
enum Command {
    /// Draws the first view of a bench scene or a model as a shaded box
    /// raster and writes the image as a PNG.
    #[command(name = "view")]
    View(DesktopView),

    /// Draws the check images into a directory: the bench scenes, then the
    /// glass chart and the valley where their paths are given. A change
    /// that leaves each image the same byte for byte leaves the view's
    /// pixels as they were.
    #[command(name = "images")]
    Images {
        /// The directory to write the images to.
        #[arg(value_name = "output-dir")]
        output: PathBuf,

        /// The path of the glass chart, built from
        /// `voxrender-bench/test-models/glass-chart.ts`.
        #[arg(value_name = "voxjz", long)]
        glass_chart: Option<String>,

        /// The path of the valley.
        #[arg(value_name = "voxjz", long)]
        valley: Option<String>,
    },

    /// Compares the shaded view of a bench scene or a model with the
    /// reference's image and prints how far they differ.
    #[command(name = "view-check")]
    ViewCheck {
        /// The start of a bench scene's name, such as `S1`, or the path of
        /// a Voxel Json model.
        #[arg(value_name = "scene")]
        scene: String,

        /// The side of the square image.
        #[arg(
            value_name = "pixels",
            long,
            default_value_t = 256,
            value_parser = value_parser!(u32).range(1..=4096)
        )]
        size: u32,

        /// Looks through a Quest 3's two eyes at the view's pose.
        #[arg(value_name = "headset", long)]
        headset: bool,

        #[command(flatten)]
        look: LookArgs,

        #[command(flatten)]
        sky: SkyArgs,

        #[command(flatten)]
        draw: Draw,
    },

    /// Compares the GPU's corner shadow fill of a bench scene or a model with
    /// the reference walk's fill and prints how far they differ.
    #[command(name = "lit-check")]
    LitCheck {
        /// The start of a bench scene's name, such as `S1`, or the path of
        /// a Voxel Json model.
        #[arg(value_name = "scene")]
        scene: String,
    },

    /// Moves a moving bench scene's placements in its view through a few
    /// fixed times and compares each image with views built at that time:
    /// one that can move the same placements and one that moves none.
    #[command(name = "move-check")]
    MoveCheck {
        /// The start of a moving bench scene's name, such as `S6`.
        #[arg(value_name = "scene")]
        scene: String,

        /// The side of the square image.
        #[arg(
            value_name = "pixels",
            long,
            default_value_t = 256,
            value_parser = value_parser!(u32).range(1..=4096)
        )]
        size: u32,

        /// The directory to write the moved and the still image of each
        /// pose where they differ.
        #[arg(value_name = "output-dir", long)]
        images: Option<PathBuf>,
    },

    /// Shows the Voxel Json models under a directory in a window, one at a
    /// time, as the shaded box raster draws them.
    #[command(name = "gallery")]
    Gallery(DesktopGallery),

    /// Builds a Voxel Json model as a load does and writes what the load
    /// built as the model's baked file, beside the model. A later load of
    /// the model reads the file in place of the build.
    #[command(name = "bake")]
    Bake {
        /// The path of the model.
        #[arg(value_name = "model")]
        model: PathBuf,

        /// Whether the file keeps the coarser copies a view with a detail
        /// draws.
        #[arg(
            value_name = "coarser",
            long,
            default_value_t = true,
            action = ArgAction::Set,
            num_args = 0..=1,
            default_missing_value = "true"
        )]
        coarser: bool,
    },

    /// Inspects the profiles a subcommand can apply.
    #[command(name = "profile", subcommand)]
    Profile(ProfileCommand),

    /// Inspects the stands a gallery takes by name.
    #[command(name = "stand", subcommand)]
    Stand(StandCommand),
}

/// How a view draws a scene.
#[derive(Clone, Debug, Args)]
struct Draw {
    /// The most bytes of a scene's tiles one page holds. Without it, a page
    /// holds what one storage binding does. A small page splits a small scene.
    #[arg(value_name = "bytes", long, value_parser = value_parser!(u64).range(1024..))]
    page_bytes: Option<u64>,

    /// The fewest pixels a voxel spans before a coarser copy of its object
    /// draws in its place. Without it, every voxel draws.
    #[arg(value_name = "pixels", long, value_parser = detail)]
    detail: Option<f64>,

    /// Compares through a view that keeps a history, once its frames settle.
    #[arg(value_name = "history", long)]
    history: bool,

    /// The part of the image's width and height each of a history's frames
    /// draws at, over 0 and at most 1.
    #[arg(value_name = "part", long, default_value_t = 1.0)]
    history_scale: f64,

    #[command(flatten)]
    lamps: LampArgs,
}

impl Draw {
    /// Errors if the line shades a light twice.
    fn options(&self) -> Result<ViewOptions> {
        Ok(ViewOptions {
            page_bytes: self.page_bytes,
            detail: self.detail.unwrap_or(0.0),
            history: self.history.then_some(self.history_scale),
            insets: false,
            eyes_detail: 1.0,
            turn_slack: ViewOptions::TURN_SLACK,
            mover_shadows: true,
            tile_lights: ViewOptions::TILE_LIGHTS,
            lamp_shading: self.lamps.lamp_shading,
            lamp_shadings: self.lamps.shadings().map_err(Error::Bench)?,
        })
    }
}

/// What a check image shows.
#[derive(Clone, Copy)]
enum Shows {
    /// The bench scene whose name starts with the text.
    Scene(&'static str),

    GlassChart,

    Valley,
}

/// An image of the check set, drawn as `view` draws it.
struct CheckImage {
    /// The image's file name.
    name: &'static str,

    shows: Shows,

    size: [u32; 2],

    /// The part each of a history's frames draws at, under a history.
    history: Option<f64>,

    /// The point the view looks from, then the point it looks at.
    look: Option<[[f64; 3]; 2]>,

    detail: Option<f64>,

    /// The seconds into a moving scene's motion.
    seconds: f64,
}

/// A bench scene's image, with a history at full size or none.
const fn scene_image(name: &'static str, scene: &'static str, history: bool) -> CheckImage {
    CheckImage {
        name,
        shows: Shows::Scene(scene),
        size: [420, 440],
        history: if history { Some(1.0) } else { None },
        look: None,
        detail: None,
        seconds: 0.0,
    }
}

/// A valley's image at a detail of 1.4 from `eye` to `look_at`.
const fn valley_image(
    name: &'static str,
    eye: [f64; 3],
    look_at: [f64; 3],
    history: Option<f64>,
) -> CheckImage {
    CheckImage {
        name,
        shows: Shows::Valley,
        size: [766, 478],
        history,
        look: Some([eye, look_at]),
        detail: Some(1.4),
        seconds: 0.0,
    }
}

/// The moving bench scene's image `seconds` into its motion.
const fn moving_image(name: &'static str, seconds: f64) -> CheckImage {
    CheckImage {
        seconds,
        ..scene_image(name, "S6", false)
    }
}

/// The glass chart's image, with a history at full size or none.
const fn chart_image(name: &'static str, history: bool) -> CheckImage {
    CheckImage {
        name,
        shows: Shows::GlassChart,
        size: [840, 880],
        history: if history { Some(1.0) } else { None },
        look: None,
        detail: None,
        seconds: 0.0,
    }
}

/// The check images.
const CHECK_IMAGES: [CheckImage; 21] = [
    scene_image("S1.png", "S1", false),
    scene_image("S1_h.png", "S1", true),
    scene_image("S2.png", "S2", false),
    scene_image("S2_h.png", "S2", true),
    scene_image("S3.png", "S3", false),
    scene_image("S3_h.png", "S3", true),
    scene_image("S4.png", "S4", false),
    scene_image("S4_h.png", "S4", true),
    scene_image("S5.png", "S5", false),
    scene_image("S5_h.png", "S5", true),
    moving_image("S6_0.png", 0.0),
    moving_image("S6_3.png", 3.0),
    moving_image("S6_8.png", 8.0),
    chart_image("chart.png", false),
    chart_image("chart_h.png", true),
    valley_image("high.png", HIGH[0], HIGH[1], None),
    valley_image("high_h.png", HIGH[0], HIGH[1], Some(1.0)),
    valley_image("low.png", LOW[0], LOW[1], None),
    valley_image("low_h7.png", LOW[0], LOW[1], Some(0.7)),
    valley_image(
        "river.png",
        [2400.0, 120.0, 2600.0],
        [2500.0, 60.0, 2500.0],
        None,
    ),
    valley_image("whole.png", [0.0, 2393.0, 8435.0], [0.0, 476.0, 0.0], None),
];

/// The valley's view from high over the river's bend.
const HIGH: [[f64; 3]; 2] = [[1340.0, 355.0, 1310.0], [1340.0, 305.0, 1223.4]];

/// The valley's view from low over the river's bend.
const LOW: [[f64; 3]; 2] = [[1340.0, 80.0, 1310.0], [1340.0, 44.2, 1216.6]];

/// The number of 0 or more that `text` holds.
fn detail(text: &str) -> StdResult<f64, String> {
    text.parse()
        .ok()
        .filter(|&detail: &f64| detail.is_finite() && detail >= 0.0)
        .ok_or_else(|| format!("{text:?} is not a number of 0 or more"))
}

fn main() {
    let config = BenchConfig::load().unwrap_or_else(|error| {
        eprintln!("error: {error}");
        process::exit(1);
    });

    let words: Vec<_> = env::args_os().skip(1).collect();

    let matches = parse_bench_line(&config, BenchApp::Desktop, Cli::command(), &words)
        .unwrap_or_else(|error| error.exit());

    let cli = Cli::from_arg_matches(&matches).unwrap_or_else(|error| error.exit());

    let result = match cli.command {
        Command::View(DesktopView {
            scene,
            output,
            width,
            height,
            page_bytes,
            seconds,
            look,
            sky,
            draw,
            ..
        }) => draw_options(&draw, page_bytes).and_then(|options| {
            let seconds = seconds.unwrap_or(0.0);
            let sky = sky.sky(Path::new("")).map_err(Error::Bench)?;

            view(
                &scene,
                &look,
                &options,
                &output,
                [width, height],
                seconds,
                sky,
            )
        }),

        Command::Images {
            output,
            glass_chart,
            valley,
        } => images(&output, glass_chart.as_deref(), valley.as_deref()),

        Command::ViewCheck {
            scene,
            size,
            headset,
            look,
            sky,
            draw,
        } => check(&scene, &look, &sky, &draw, size, headset),

        Command::LitCheck { scene } => check_lit(&scene),

        Command::MoveCheck {
            scene,
            size,
            images,
        } => check_moves(&scene, size, images.as_deref()),

        Command::Gallery(DesktopGallery {
            directory,
            model,
            width,
            height,
            seconds,
            places,
            draw,
            sky,
            ..
        }) => places
            .places(&config)
            .map_err(Error::Bench)
            .and_then(|places| {
                GalleryWindow::run(
                    &directory,
                    model.as_deref(),
                    [width, height],
                    draw_options(&draw, None)?,
                    sky.sky(Path::new("")).map_err(Error::Bench)?,
                    places,
                    seconds,
                )
            }),

        Command::Bake { model, coarser } => bake(&model, coarser),

        Command::Profile(profile) => Ok(profile.execute(&config)),
        Command::Stand(stand) => Ok(stand.execute(&config)),
    };

    match result {
        Ok(report) => print!("{report}"),

        Err(error) => {
            eprintln!("error: {error}");
            process::exit(1);
        }
    }
}

/// The high-performance adapter's device, for a draw with no window.
fn headless_gpu() -> Result<Gpu> {
    open_gpu(&Instance::default(), None).map(|(_, gpu)| gpu)
}

/// The model at the path `scene` under its bloom, or else the bench scene
/// whose name starts with `scene` under none.
fn scene_of(scene: &str) -> Result<(RenderScene, RenderBloom)> {
    let path = Path::new(scene);

    if path.is_file() {
        return model_scene(path).map_err(Error::Renderer);
    }

    bench_scene(scene)
        .map(|scene| (scene, RenderBloom::default()))
        .ok_or_else(|| Error::Bench(BenchError::NoScene(scene.to_owned())))
}

/// Moves the first view of `scene` to where `look` looks from, if it
/// looks from anywhere.
fn look_through(scene: &mut RenderScene, look: &LookArgs) -> Result<()> {
    if let (Some(eye), Some(look_at)) = (&look.eye, &look.look_at) {
        let point = |values: &[f64]| [values[0], values[1], values[2]];

        look_from(scene, point(eye), point(look_at)).map_err(Error::Bench)?;
    }

    Ok(())
}

fn looked(scene: &str, look: &LookArgs) -> Result<(RenderScene, RenderBloom)> {
    let (mut render_scene, bloom) = scene_of(scene)?;

    look_through(&mut render_scene, look)?;

    Ok((render_scene, bloom))
}

fn check(
    scene: &str,
    look: &LookArgs,
    sky: &SkyArgs,
    draw: &Draw,
    size: u32,
    headset: bool,
) -> Result<String> {
    let (mut render_scene, bloom) = looked(scene, look)?;

    if let Some(sky) = sky.sky(Path::new("")).map_err(Error::Bench)? {
        render_scene
            .set_sky(Some(sky))
            .map_err(|error| Error::Bench(BenchError::Render(error)))?;
    }

    let view_ids = if headset {
        retain_headset_views(&mut render_scene).map_err(Error::Bench)?
    } else {
        let (view_id, _) = render_scene
            .iter_views()
            .next()
            .ok_or(Error::Bench(BenchError::NoView))?;

        [view_id; 2]
    };

    let gpu = headless_gpu()?;

    view_check(
        &gpu,
        &render_scene,
        bloom,
        view_ids,
        size,
        size,
        &draw.options()?,
    )
    .map_err(Error::Renderer)
}

fn check_lit(scene: &str) -> Result<String> {
    let (render_scene, _) = scene_of(scene)?;
    let gpu = headless_gpu()?;

    lit_check(&gpu, &render_scene).map_err(Error::Renderer)
}

/// The times a move check poses a moving scene at, in seconds.
const MOVE_TIMES: [f64; 7] = [0.0, 1.5, 4.0, 8.0, 9.0, 13.0, 21.0];

/// The mover and the time in seconds whose center a move check's second
/// view looks from.
const MOVE_EYE: (usize, f64) = (1, 4.0);

/// Checks the moves of `scene`'s movers through its first view, then from
/// [`MOVE_EYE`] along +X. Writes the images of each pose where the moved
/// and the still view differ into `images`, where given.
fn check_moves(scene: &str, size: u32, images: Option<&Path>) -> Result<String> {
    let (mut render_scene, _) = scene_of(scene)?;

    let motion = BenchMotion::of(scene)
        .ok_or_else(|| Error::Bench(BenchError::NoScene(scene.to_owned())))?;

    let (view_id, _) = render_scene
        .iter_views()
        .next()
        .ok_or(Error::Bench(BenchError::NoView))?;

    let poses: Vec<_> = MOVE_TIMES
        .iter()
        .map(|&seconds| motion.at(seconds))
        .collect();
    let gpu = headless_gpu()?;
    let options = ViewOptions {
        turn_slack: ViewOptions::TURN_SLACK,
        mover_shadows: true,
        tile_lights: ViewOptions::TILE_LIGHTS,
        ..ViewOptions::default()
    };

    let mut kept = Vec::new();

    let mut report = move_check(
        &gpu,
        &mut render_scene,
        view_id,
        &poses,
        size,
        &options,
        &mut |name, texels| kept.push((name, texels.to_vec())),
    )
    .map_err(Error::Renderer)?;

    let (mover, seconds) = MOVE_EYE;
    let eye = motion.center_at(mover, seconds);

    look_from(
        &mut render_scene,
        eye.to_array(),
        (eye + TyVector3F64::X).to_array(),
    )
    .map_err(Error::Bench)?;

    report += &format!("from mover {mover}'s center at {seconds} s:\n");
    report += &move_check(
        &gpu,
        &mut render_scene,
        view_id,
        &poses,
        size,
        &options,
        &mut |name, texels| kept.push((format!("inside-{name}"), texels.to_vec())),
    )
    .map_err(Error::Renderer)?;

    if let Some(images) = images {
        fs::create_dir_all(images).map_err(Error::Write)?;

        for (name, texels) in &kept {
            write_png(&images.join(format!("{name}.png")), [size, size], texels)?;
        }
    }

    Ok(report)
}

/// Draws `scene` from where `look` looks and writes the image to `output`.
/// A moving bench scene stands where its motion has it `seconds` in.
/// Returns a line for a model whose baked file is stale.
fn view(
    scene: &str,
    look: &LookArgs,
    options: &ViewOptions,
    output: &Path,
    size: [u32; 2],
    seconds: f64,
    sky: Option<RenderSky>,
) -> Result<String> {
    let gpu = headless_gpu()?;
    let device = &gpu.device;
    let format = TextureFormat::Rgba8UnormSrgb;
    let [width, height] = size;
    let path = Path::new(scene);
    let mut report = String::new();

    // A model's frame holds the model's view alone because the model loads
    // an object at a time.
    let (mut boxes, mut frame) = if path.is_file() {
        let model =
            ModelView::load(&gpu, path, format, size, options, sky).map_err(Error::Renderer)?;

        let mut frame = RenderScene::default();

        frame
            .retain_view(model.view)
            .map_err(|error| Error::Bench(BenchError::Render(error)))?;

        if let Some(stale) = model.stale {
            report = format!("the model's baked file is stale: {stale}\n");
        }

        (model.boxes, frame)
    } else {
        let (mut render_scene, bloom) = scene_of(scene)?;
        let glass = BoxView::draws_glass(device);

        if let Some(sky) = sky {
            render_scene
                .set_sky(Some(sky))
                .map_err(|error| Error::Bench(BenchError::Render(error)))?;
        }

        let mut tiles =
            TileScene::of(&render_scene, glass, options.detail > 0.0).map_err(Error::Renderer)?;

        let motion = BenchMotion::of(scene);
        let movers = motion.as_ref().map(|motion| motion.mark(&mut tiles));

        let mut boxes =
            BoxView::new(&gpu, &tiles, bloom, format, size, options).map_err(Error::Renderer)?;

        if let (Some(motion), Some(movers)) = (&motion, &movers) {
            for (mover, transform) in motion.moves(movers, seconds) {
                boxes.move_to(mover, transform);
            }
        }

        (boxes, render_scene)
    };

    look_through(&mut frame, look)?;
    shape_view(&mut frame, width, height).map_err(Error::Bench)?;

    let (view_id, _) = frame
        .iter_views()
        .next()
        .ok_or(Error::Bench(BenchError::NoView))?;

    let [texels, _] =
        view_image(&gpu, &mut boxes, &frame, [view_id; 2]).map_err(Error::Renderer)?;

    write_png(output, size, &texels)?;

    Ok(report)
}

/// Writes `texels`, an sRGB image of `size` with four bytes a pixel, to
/// `output` as a PNG.
fn write_png(output: &Path, size: [u32; 2], texels: &[u8]) -> Result<()> {
    let [width, height] = size;
    let file = File::create(output).map_err(Error::Write)?;
    let mut encoder = Encoder::new(BufWriter::new(file), width, height);

    encoder.set_color(ColorType::Rgba);
    encoder.set_depth(BitDepth::Eight);
    encoder.set_source_srgb(SrgbRenderingIntent::Perceptual);

    encoder
        .write_header()
        .and_then(|mut writer| writer.write_image_data(texels))
        .map_err(Error::Png)
}

/// Draws the check images into `output`, each beside its name. Leaves out
/// the glass chart's and the valley's images where their paths are absent,
/// and says so.
fn images(output: &Path, glass_chart: Option<&str>, valley: Option<&str>) -> Result<String> {
    fs::create_dir_all(output).map_err(Error::Write)?;

    let mut report = String::new();

    for image in &CHECK_IMAGES {
        let scene = match image.shows {
            Shows::Scene(scene) => Some(scene),
            Shows::GlassChart => glass_chart,
            Shows::Valley => valley,
        };

        let Some(scene) = scene else {
            report += &format!("left out {}: no path for its model\n", image.name);

            continue;
        };

        let look = LookArgs {
            eye: image.look.map(|[eye, _]| eye.to_vec()),
            look_at: image.look.map(|[_, look_at]| look_at.to_vec()),
        };

        let options = ViewOptions {
            page_bytes: None,
            detail: image.detail.unwrap_or(0.0),
            history: image.history,
            insets: false,
            eyes_detail: 1.0,
            turn_slack: ViewOptions::TURN_SLACK,
            mover_shadows: true,
            tile_lights: ViewOptions::TILE_LIGHTS,
            ..ViewOptions::default()
        };

        let path = output.join(image.name);

        report += &view(
            scene,
            &look,
            &options,
            &path,
            image.size,
            image.seconds,
            None,
        )?;
        report += &format!("wrote {}\n", path.display());
    }

    Ok(report)
}

/// Writes the baked file of the model at `model` on the high-performance
/// adapter's device. Returns a line with the file's path and its bytes.
fn bake(model: &Path, coarser: bool) -> Result<String> {
    let gpu = headless_gpu()?;

    let bytes = ModelBake::write(&gpu, model, coarser).map_err(Error::Renderer)?;

    Ok(format!(
        "wrote {}, {bytes} bytes\n",
        ModelBake::path(model).display()
    ))
}

/// The options of a view that `draw` draws, with pages of `page_bytes`.
/// Errors if the line and its profiles leave a value unset.
fn draw_options(draw: &DrawArgs, page_bytes: Option<u64>) -> Result<ViewOptions> {
    Ok(ViewOptions {
        page_bytes,
        detail: draw.detail().map_err(Error::Bench)?,
        history: draw.history().map_err(Error::Bench)?,
        insets: false,
        eyes_detail: 1.0,
        turn_slack: draw.turn_slack,
        mover_shadows: true,
        tile_lights: draw.tile_lights,
        lamp_shading: draw.lamps.lamp_shading,
        lamp_shadings: draw.lamps.shadings().map_err(Error::Bench)?,
    })
}
