//! voxrender-bench's box view as a desktop app. A subcommand draws or checks
//! one view of a scene with no window, shows a gallery of models in one, or
//! writes a model's baked file.

use clap::{ArgAction, Args, Parser, Subcommand, value_parser};
use png::{BitDepth, ColorType, Encoder, SrgbRenderingIntent};
use std::{
    fs::{self, File},
    io::BufWriter,
    path::{Path, PathBuf},
    process,
    result::Result as StdResult,
};
use voxrender::{RenderBloom, RenderScene};
use voxrender_bench::{
    BoxView, Error as BenchError, Gpu, ModelBake, ModelView, TileScene, ViewOptions, bench_scene,
    lit_check, look_from, model_scene, retain_headset_views, shape_view, view_check, view_image,
};
use wgpu::{Instance, TextureFormat};

// Internal API

mod error;
mod gallery_keys;
mod gallery_window;
mod open_gpu;
mod result;
mod window_blit;

pub(crate) use error::*;
pub(crate) use gallery_keys::*;
pub(crate) use gallery_window::*;
pub(crate) use open_gpu::*;
pub(crate) use result::*;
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
    View {
        /// The start of a bench scene's name, such as `S1`, or the path of
        /// a Voxel Json model.
        #[arg(value_name = "scene")]
        scene: String,

        /// The PNG to write.
        #[arg(value_name = "output-png")]
        output: PathBuf,

        /// The width of the image.
        #[arg(
            value_name = "pixels",
            long,
            default_value_t = 1680,
            value_parser = value_parser!(u32).range(1..=8192)
        )]
        width: u32,

        /// The height of the image.
        #[arg(
            value_name = "pixels",
            long,
            default_value_t = 1760,
            value_parser = value_parser!(u32).range(1..=8192)
        )]
        height: u32,

        /// Draws the frames that settle a history before the image's, so
        /// each pixel holds samples from across its span.
        #[arg(value_name = "history", long)]
        history: bool,

        /// The part of the image's width and height each of the history's
        /// frames draws at.
        #[arg(
            value_name = "part",
            long,
            requires = "history",
            default_value_t = 1.0,
            value_parser = part
        )]
        history_scale: f64,

        #[command(flatten)]
        look: Look,

        #[command(flatten)]
        draw: Draw,
    },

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
        look: Look,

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

    /// Shows the Voxel Json models under a directory in a window, one at a
    /// time, as the shaded box raster draws them.
    #[command(name = "gallery")]
    Gallery {
        /// The directory that holds the models.
        #[arg(value_name = "models-dir")]
        directory: PathBuf,

        /// Text from the path of the model the gallery opens with, in place
        /// of the first.
        #[arg(value_name = "text", long)]
        model: Option<String>,

        /// The width the window opens at, in the display's points.
        #[arg(
            value_name = "points",
            long,
            default_value_t = 1280,
            value_parser = value_parser!(u32).range(1..=4096)
        )]
        width: u32,

        /// The height the window opens at, in the display's points.
        #[arg(
            value_name = "points",
            long,
            default_value_t = 800,
            value_parser = value_parser!(u32).range(1..=4096)
        )]
        height: u32,

        /// The fewest pixels a voxel spans before a coarser copy of its
        /// object draws in its place. Without it, every voxel draws.
        #[arg(value_name = "pixels", long, value_parser = detail)]
        detail: Option<f64>,

        /// Mixes each frame's pixels with what the frames before showed of
        /// the same points, which stills the shimmer of far voxels.
        #[arg(value_name = "history", long)]
        history: bool,

        /// The part of the window's width and height each frame draws at.
        /// The history fills the rest of the pixels, which costs a moving
        /// view some of its sharpness.
        #[arg(
            value_name = "part",
            long,
            requires = "history",
            default_value_t = 1.0,
            value_parser = part
        )]
        history_scale: f64,

        /// The seconds the window stays open. Without it, the window stays
        /// open until someone closes it.
        #[arg(value_name = "seconds", long)]
        seconds: Option<f64>,
    },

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
}

/// Where a view looks from in place of the scene's first view.
#[derive(Clone, Debug, Args)]
struct Look {
    /// The point the view looks from, in the scene's meters.
    #[arg(
        value_name = "meters",
        long,
        num_args = 3,
        allow_negative_numbers = true,
        requires = "look_at"
    )]
    eye: Option<Vec<f64>>,

    /// The point the view looks at, with +Y up.
    #[arg(
        value_name = "meters",
        long,
        num_args = 3,
        allow_negative_numbers = true,
        requires = "eye"
    )]
    look_at: Option<Vec<f64>>,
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
}

impl Draw {
    fn options(&self) -> ViewOptions {
        ViewOptions {
            page_bytes: self.page_bytes,
            detail: self.detail.unwrap_or(0.0),
            history: None,
            insets: false,
            eyes_detail: 1.0,
            turn_slack: ViewOptions::TURN_SLACK,
        }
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
    }
}

/// The check images.
const CHECK_IMAGES: [CheckImage; 18] = [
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

/// The number over 0 and at most 1 that `text` holds.
fn part(text: &str) -> StdResult<f64, String> {
    text.parse()
        .ok()
        .filter(|&part: &f64| part > 0.0 && part <= 1.0)
        .ok_or_else(|| format!("{text:?} is not a number over 0 and at most 1"))
}

/// The number of 0 or more that `text` holds.
fn detail(text: &str) -> StdResult<f64, String> {
    text.parse()
        .ok()
        .filter(|&detail: &f64| detail.is_finite() && detail >= 0.0)
        .ok_or_else(|| format!("{text:?} is not a number of 0 or more"))
}

fn main() {
    let cli = Cli::parse();

    let result = match cli.command {
        Command::View {
            scene,
            output,
            width,
            height,
            history,
            history_scale,
            look,
            draw,
        } => {
            let options = ViewOptions {
                history: history.then_some(history_scale),
                ..draw.options()
            };

            view(&scene, &look, &options, &output, [width, height])
        }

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
            draw,
        } => check(&scene, &look, &draw, size, headset),

        Command::LitCheck { scene } => check_lit(&scene),

        Command::Gallery {
            directory,
            model,
            width,
            height,
            detail,
            history,
            history_scale,
            seconds,
        } => GalleryWindow::run(
            &directory,
            model.as_deref(),
            [width, height],
            ViewOptions {
                page_bytes: None,
                detail: detail.unwrap_or(0.0),
                history: history.then_some(history_scale),
                insets: false,
                eyes_detail: 1.0,
                turn_slack: ViewOptions::TURN_SLACK,
            },
            seconds,
        ),

        Command::Bake { model, coarser } => bake(&model, coarser),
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
        return model_scene(path).map_err(Error::Bench);
    }

    bench_scene(scene)
        .map(|scene| (scene, RenderBloom::default()))
        .ok_or_else(|| Error::Bench(BenchError::NoScene(scene.to_owned())))
}

/// Moves the first view of `scene` to where `look` looks from, if it
/// looks from anywhere.
fn look_through(scene: &mut RenderScene, look: &Look) -> Result<()> {
    if let (Some(eye), Some(look_at)) = (&look.eye, &look.look_at) {
        let point = |values: &[f64]| [values[0], values[1], values[2]];

        look_from(scene, point(eye), point(look_at)).map_err(Error::Bench)?;
    }

    Ok(())
}

fn looked(scene: &str, look: &Look) -> Result<(RenderScene, RenderBloom)> {
    let (mut render_scene, bloom) = scene_of(scene)?;

    look_through(&mut render_scene, look)?;

    Ok((render_scene, bloom))
}

fn check(scene: &str, look: &Look, draw: &Draw, size: u32, headset: bool) -> Result<String> {
    let (mut render_scene, bloom) = looked(scene, look)?;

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
        &draw.options(),
    )
    .map_err(Error::Bench)
}

fn check_lit(scene: &str) -> Result<String> {
    let (render_scene, _) = scene_of(scene)?;
    let gpu = headless_gpu()?;

    lit_check(&gpu, &render_scene).map_err(Error::Bench)
}

/// Draws `scene` from where `look` looks and writes the image to `output`.
/// Returns a line for a model whose baked file is stale.
fn view(
    scene: &str,
    look: &Look,
    options: &ViewOptions,
    output: &Path,
    size: [u32; 2],
) -> Result<String> {
    let gpu = headless_gpu()?;
    let (device, queue) = (&gpu.device, &gpu.queue);
    let format = TextureFormat::Rgba8UnormSrgb;
    let [width, height] = size;
    let path = Path::new(scene);
    let mut report = String::new();

    // A model's frame holds the model's view alone because the model loads
    // an object at a time.
    let (mut boxes, mut frame) = if path.is_file() {
        let model =
            ModelView::load(device, queue, path, format, size, options).map_err(Error::Bench)?;

        let mut frame = RenderScene::default();

        frame
            .retain_view(model.view)
            .map_err(|error| Error::Bench(BenchError::Render(error)))?;

        if let Some(stale) = model.stale {
            report = format!("the model's baked file is stale: {stale}\n");
        }

        (model.boxes, frame)
    } else {
        let (render_scene, bloom) = scene_of(scene)?;
        let glass = BoxView::draws_glass(device);

        let boxes = TileScene::of(&render_scene, glass, options.detail > 0.0)
            .and_then(|tiles| BoxView::new(device, queue, &tiles, bloom, format, size, options))
            .map_err(Error::Bench)?;

        (boxes, render_scene)
    };

    look_through(&mut frame, look)?;
    shape_view(&mut frame, width, height).map_err(Error::Bench)?;

    let (view_id, _) = frame
        .iter_views()
        .next()
        .ok_or(Error::Bench(BenchError::NoView))?;

    let [texels, _] = view_image(&gpu, &mut boxes, &frame, [view_id; 2]).map_err(Error::Bench)?;

    let file = File::create(output).map_err(Error::Write)?;
    let mut encoder = Encoder::new(BufWriter::new(file), width, height);

    encoder.set_color(ColorType::Rgba);
    encoder.set_depth(BitDepth::Eight);
    encoder.set_source_srgb(SrgbRenderingIntent::Perceptual);

    encoder
        .write_header()
        .and_then(|mut writer| writer.write_image_data(&texels))
        .map_err(Error::Png)?;

    Ok(report)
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

        let look = Look {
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
        };

        let path = output.join(image.name);

        report += &view(scene, &look, &options, &path, image.size)?;
        report += &format!("wrote {}\n", path.display());
    }

    Ok(report)
}

/// Writes the baked file of the model at `model` on the high-performance
/// adapter's device. Returns a line with the file's path and its bytes.
fn bake(model: &Path, coarser: bool) -> Result<String> {
    let gpu = headless_gpu()?;

    let bytes = ModelBake::write(&gpu.device, &gpu.queue, model, coarser).map_err(Error::Bench)?;

    Ok(format!(
        "wrote {}, {bytes} bytes\n",
        ModelBake::path(model).display()
    ))
}
