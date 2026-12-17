use crate::{Error, GalleryControls, HeadsetEye, HeadsetStand, HeadsetView, Result, StandPin};
use std::{
    f64::consts::FRAC_PI_2,
    fs,
    io::Result as IOResult,
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
};
use ty_math::{TyBoundsF64, TyQuaternionF64, TyVector3F64};
use voxanim::{ClipPlayer, Result as AnimResult};
use voxanim_voxrender::wgpu::{AnimatedModel, ViewMovers, ViewPose};
use voxcore::VoxMain;
use voxrender::RenderSky;
use voxrender_wgpu::{
    Error as RendererError, Gpu, ModelView, ViewHistory, ViewOptions, ViewTarget,
};
use wgpu::{Color, CommandEncoder, TextureFormat};

/// The meters a second the wearer moves at full speed, in the headset's
/// meters.
const SPEED: f64 = 1.5;

/// The radians a second the wearer turns at full speed.
const TURN: f64 = FRAC_PI_2;

/// The times a model grows in a second at full speed.
const GROWTH: f64 = 4.0;

/// The most seconds one frame moves the wearer by. A longer gap between
/// two frames is a stall.
const STEP: f64 = 0.1;

/// The color the eyes clear to before the first model lands.
const EMPTY: Color = Color {
    r: 0.5,
    g: 0.5,
    b: 0.5,
    a: 1.0,
};

/// The share of its light the sky keeps while a model loads.
const DIM: f64 = 0.7;

/// The Voxel Json models under a directory, shown one at a time around a
/// headset's wearer through a [`HeadsetView`]. A model lands on a table
/// before the wearer. It loads on a separate thread as [`ModelView::load`]
/// loads it, while the model before it stays in view under a dimmed sky.
pub struct ModelGallery {
    gpu: Gpu,

    format: TextureFormat,

    size: [u32; 2],

    /// How each model's view draws.
    options: ViewOptions,

    sky: Option<RenderSky>,

    play_clips: bool,

    /// The part [`draw_at`](Self::draw_at) set, while it set one.
    part: Option<f64>,

    /// The detail [`merge_under`](Self::merge_under) set, while it set one.
    detail: Option<f64>,

    /// The pin [`pin`](Self::pin) set and the frames it has held, while
    /// it holds one.
    pinned: Option<(StandPin, u32)>,

    /// The pin whose stand [`place`](Self::place) set, until a model in view
    /// takes it.
    placed: Option<StandPin>,

    directory: PathBuf,

    /// The models' documents, in the order of their paths.
    paths: Vec<PathBuf>,

    shown: Option<Shown>,

    /// The index of the model the wearer last asked for.
    wanted: usize,

    /// The index of the model on the loading thread, and where its result
    /// lands.
    loading: Option<(usize, Receiver<Loaded>)>,

    /// The index of the model whose load failed, when the last load to end
    /// did.
    failed: Option<usize>,
}

/// A model in view.
struct Shown {
    view: HeadsetView,

    bounds: TyBoundsF64,

    /// Whether the last switch set the model on the table.
    table: bool,

    /// The model's index among the gallery's.
    index: usize,

    playing: Option<Playing>,
}

/// A model's clip as it plays.
struct Playing {
    document: VoxMain,

    movers: ViewMovers,

    player: ClipPlayer,
}

impl Playing {
    /// Moves the clip on by `seconds` and shows its pose in `view`.
    fn show(&mut self, seconds: f64, view: &mut HeadsetView) -> AnimResult<()> {
        self.player.advance(seconds)?;

        let mut pose = ViewPose {
            document: &self.document,
            movers: &self.movers,
            view: view.boxes_mut(),
        };

        self.player.show(&mut pose, self.document.state())
    }
}

/// What a loading thread sends back: the model's view on its table, its
/// bounds, what the load's line says of it, and its clip where it plays
/// one, or why the load failed.
type Loaded = Result<(HeadsetView, TyBoundsF64, String, Option<Playing>)>;

impl ModelGallery {
    /// The format of the depth a pass that draws the gallery clears to
    /// zero.
    pub const DEPTH: TextureFormat = HeadsetView::DEPTH;

    /// Lists the `.voxj` and `.voxjz` documents under `directory` and
    /// starts loading the first for a two-layer target of `format` whose
    /// width and height are `size`. With `first`, the gallery starts at the
    /// first document whose path under `directory` holds that text. Each
    /// model's view draws as `options` say, under `sky`, and keeps coarser
    /// copies where their detail is over zero. With `play_clips`, each
    /// model with a clip plays its first clip. Errors if the directory does
    /// not list, holds no document, or holds none with `first` in its path.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        gpu: &Gpu,
        directory: &Path,
        first: Option<&str>,
        format: TextureFormat,
        size: [u32; 2],
        options: ViewOptions,
        sky: Option<RenderSky>,
        play_clips: bool,
    ) -> Result<Self> {
        let mut paths = Vec::new();

        list(directory, &mut paths).map_err(|error| Error::Models {
            directory: directory.to_owned(),
            error: error.to_string(),
        })?;

        paths.sort();

        if paths.is_empty() {
            return Err(Error::Models {
                directory: directory.to_owned(),
                error: "it holds no .voxj or .voxjz document".to_owned(),
            });
        }

        let mut gallery = ModelGallery {
            gpu: gpu.clone(),
            format,
            size,
            options,
            sky,
            play_clips,
            part: None,
            detail: None,
            pinned: None,
            placed: None,
            directory: directory.to_owned(),
            paths,
            shown: None,
            wanted: 0,
            loading: None,
            failed: None,
        };

        if let Some(first) = first {
            gallery.wanted = (0..gallery.paths.len())
                .find(|&index| gallery.name(index).contains(first))
                .ok_or_else(|| Error::Models {
                    directory: directory.to_owned(),
                    error: format!("no document's path holds {first:?}"),
                })?;
        }

        gallery.load();

        Ok(gallery)
    }

    /// How many models the gallery holds, at least one.
    pub fn count(&self) -> usize {
        self.paths.len()
    }

    /// The path under the gallery's directory of the model in view, or
    /// `None` before the first model lands.
    pub fn shown(&self) -> Option<String> {
        self.shown.as_ref().map(|shown| self.name(shown.index))
    }

    /// The stand of the model in view, or `None` before the first model
    /// lands.
    pub fn stand(&self) -> Option<HeadsetStand> {
        self.shown.as_ref().map(|shown| shown.view.stand)
    }

    /// Whether a pin holds each model's view.
    pub fn pinned(&self) -> bool {
        self.pinned.is_some()
    }

    /// Holds each model's view at `pin` from the next frame on, in place of
    /// the controls and the head, or hands the view back to them at `None`.
    /// A walk's frames count from here.
    pub fn pin(&mut self, pin: Option<StandPin>) {
        self.pinned = pin.map(|pin| (pin, 0));
    }

    /// Moves the view to `pin`'s stand at the next frame with a model in
    /// view. The controls and the head steer on from there, and the head
    /// looks where it does. Errors if the pin walks or spins.
    pub fn place(&mut self, pin: StandPin) -> Result<()> {
        if let StandPin::At { speed, spin, .. } = pin
            && (speed > 0.0 || spin != 0.0)
        {
            return Err(Error::PlacedWalk {
                pin: pin.to_string(),
            });
        }

        self.placed = Some(pin);

        Ok(())
    }

    /// Sets the part of the target's width and height each model's boxes
    /// draw at from the next frame on. Errors as
    /// [`ViewHistory::scene_size`] does, and if the part is over the one
    /// the gallery's options hold or the options keep no history.
    pub fn draw_at(&mut self, part: f64) -> Result<()> {
        ViewHistory::scene_size(self.size, part).map_err(Error::Renderer)?;

        if !(self.options.history).is_some_and(|most| part <= most) {
            return Err(Error::Renderer(RendererError::DrawnPart { part }));
        }

        self.part = Some(part);

        Ok(())
    }

    /// Sets the pixels a cell spans under which each model draws coarser
    /// copies from the next frame on. Errors unless the detail is a number
    /// of 0 or more, and if it is over 0 where the gallery's options keep
    /// no coarser copy.
    pub fn merge_under(&mut self, detail: f64) -> Result<()> {
        let merges = detail > 0.0;

        if !(detail.is_finite() && detail >= 0.0) || (merges && self.options.detail <= 0.0) {
            return Err(Error::Renderer(RendererError::MergedDetail { detail }));
        }

        self.detail = Some(detail);

        Ok(())
    }

    /// Does what `controls` ask, takes a model that finished loading, and
    /// readies the next draw for `eyes`, left then right, `seconds` after
    /// the last. `insets` holds the views of a foveated inset where the
    /// gallery's options draw them. Returns the line that reports such a
    /// model, or why it failed to load.
    pub fn prepare(
        &mut self,
        controls: &GalleryControls,
        eyes: &[HeadsetEye; 2],
        insets: Option<&[HeadsetEye; 2]>,
        seconds: f64,
    ) -> Option<String> {
        let count = i64::try_from(self.paths.len()).expect("a gallery's models number under 2^63");
        let wanted = i64::try_from(self.wanted).expect("an index is under the count");

        self.wanted = usize::try_from((wanted + i64::from(controls.step)).rem_euclid(count))
            .expect("a remainder is under the count");

        let mut line = self.land();

        let shown = self.shown.as_ref().map(|shown| shown.index);

        if loads(self.wanted, self.loading.is_some(), shown, self.failed) {
            self.load();
        }

        // The model whose clip stopped, and why.
        let mut stopped = None;

        if let Some(shown) = &mut self.shown {
            if let Some(pin) = self.placed.take() {
                shown.view.stand = pin.stand(&shown.bounds, 0);
                shown.table = matches!(pin, StandPin::Table { .. });
            }

            let (eyes, insets) = match &mut self.pinned {
                Some((pin, frames)) => {
                    shown.view.stand = pin.stand(&shown.bounds, *frames);
                    *frames += 1;

                    (pin.eyes(eyes), insets.map(|insets| pin.eyes(insets)))
                }

                None => {
                    shown.view.stand = steered(
                        shown.view.stand,
                        &shown.bounds,
                        &mut shown.table,
                        controls,
                        eyes,
                        seconds.min(STEP),
                    );

                    (*eyes, insets.copied())
                }
            };

            if let Some(part) = self.part {
                (shown.view.draw_at(part))
                    .expect("the gallery checked the part against its options");
            }

            if let Some(detail) = self.detail {
                (shown.view.merge_under(detail)).expect("the gallery checked the detail");
            }

            if let Some(playing) = &mut shown.playing
                && let Err(error) = playing.show(seconds, &mut shown.view)
            {
                shown.playing = None;
                stopped = Some((shown.index, error));
            }

            shown
                .view
                .prepare(self.gpu.queue.ungated(), &eyes, insets.as_ref());
        }

        if let Some((index, error)) = stopped {
            let stopped = format!("{}: its clip stopped: {error}", self.name(index));

            line = Some(line.map_or(stopped.clone(), |line| format!("{line}; {stopped}")));
        }

        line
    }

    /// Encodes a frame of the model in view over `targets`, a target for
    /// each pair of eyes, under a sky dimmed while the next model loads.
    /// Before the first model lands, the frame clears the targets to gray.
    pub fn encode(&self, encoder: &mut CommandEncoder, targets: &[ViewTarget<'_>]) {
        let Some(shown) = &self.shown else {
            for target in targets {
                target.begin(encoder, "eyes", Some(EMPTY), true);
            }

            return;
        };

        let sky = shown.view.sky();
        let lit = if self.loading.is_some() { DIM } else { 1.0 };

        let clear = Color {
            r: sky.r * lit,
            g: sky.g * lit,
            b: sky.b * lit,
            a: sky.a,
        };

        shown.view.encode(encoder, targets, clear);
    }

    /// The path of model `index` under the gallery's directory.
    fn name(&self, index: usize) -> String {
        let path = &self.paths[index];

        path.strip_prefix(&self.directory)
            .unwrap_or(path)
            .display()
            .to_string()
    }

    /// Starts a thread that loads the wanted model.
    fn load(&mut self) {
        let (sender, receiver) = mpsc::channel();
        let gpu = self.gpu.clone();
        let path = self.paths[self.wanted].clone();
        let format = self.format;
        let size = self.size;
        let options = self.options.clone();
        let sky = self.sky.clone();
        let play_clips = self.play_clips;

        thread::spawn(move || {
            let loaded = if play_clips {
                AnimatedModel::load(&gpu, &path, format, size, &options, sky).map(played)
            } else {
                (ModelView::load(&gpu, &path, format, size, &options, sky))
                    .map(|model| (model, None))
            };

            let loaded = (loaded.map_err(Error::Renderer)).map(|(model, playing)| {
                let mut report = report(&model);

                if let Some(playing) = &playing {
                    let clip = (playing.document.clip(playing.player.clip_id()))
                        .expect("the player's clip is the document's");

                    report += &format!(", playing its clip {:?}", clip.name);
                }

                let view = HeadsetView::new(model.boxes, HeadsetStand::table(&model.bounds));

                (view, model.bounds, report, playing)
            });

            // The gallery may have gone, and then nobody waits.
            let _ = sender.send(loaded);
        });

        self.loading = Some((self.wanted, receiver));
    }

    /// Takes the loading thread's model once it has one, and shows the
    /// model when the wearer still wants it. Returns the line that reports
    /// the model.
    fn land(&mut self) -> Option<String> {
        let (index, receiver) = self.loading.as_ref()?;
        let index = *index;

        let loaded = match receiver.try_recv() {
            Ok(loaded) => loaded,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err(Error::Models {
                directory: self.directory.clone(),
                error: "a loading thread stopped".to_owned(),
            }),
        };

        self.loading = None;
        self.failed = loaded.is_err().then_some(index);

        let name = self.name(index);
        let place = format!("{} of {}", index + 1, self.paths.len());

        match loaded {
            Ok((view, bounds, report, playing)) => {
                if index == self.wanted {
                    self.shown = Some(Shown {
                        view,
                        bounds,
                        table: true,
                        index,
                        playing,
                    });
                }

                Some(format!("{place} {name}: {report}"))
            }

            // The model before stays in view, and the next step moves past
            // the one that failed.
            Err(error) => Some(format!("{place} {name}: {error}")),
        }
    }
}

/// `model`'s view, with its first clip ready to play where its document
/// holds one.
fn played(model: AnimatedModel) -> (ModelView, Option<Playing>) {
    let AnimatedModel {
        model,
        document,
        movers,
    } = model;

    let playing = movers.map(|movers| {
        let (clip_id, _) = (document.iter_clips().next()).expect("a model with movers has a clip");
        let player =
            ClipPlayer::new(document.state(), clip_id).expect("the clip is the document's");

        Playing {
            document,
            movers,
            player,
        }
    });

    (model, playing)
}

/// What a load's line says of `model`.
fn report(model: &ModelView) -> String {
    let [tiled, viewed] = model.seconds;

    let mut report = format!(
        "loaded in {:.0} ms, its tiles in {:.0} ms, its shadows in {:.0} ms for {} cells",
        (tiled + viewed) * 1e3,
        tiled * 1e3,
        model.boxes.lit_seconds() * 1e3,
        model.boxes.lit_cells()
    );

    if model.baked {
        report += ", from its baked file";
    }

    if let Some(stale) = &model.stale {
        report += &format!(", with its baked file stale: {stale}");
    }

    report
}

/// Whether a gallery starts loading model `wanted`. It does unless a load
/// is under way, the model is the one `shown`, or the last load to end was
/// the model's and `failed`.
fn loads(wanted: usize, loading: bool, shown: Option<usize>, failed: Option<usize>) -> bool {
    !loading && shown != Some(wanted) && failed != Some(wanted)
}

/// Appends the `.voxj` and `.voxjz` documents under `directory` to `paths`.
fn list(directory: &Path, paths: &mut Vec<PathBuf>) -> IOResult<()> {
    for entry in fs::read_dir(directory)? {
        let path = entry?.path();

        if path.is_dir() {
            list(&path, paths)?;
        } else if path
            .extension()
            .is_some_and(|extension| extension == "voxj" || extension == "voxjz")
        {
            paths.push(path);
        }
    }

    Ok(())
}

/// `stand` as `controls` leave it after `seconds`. It turns and grows about
/// the head between `eyes`. A switch flips `table` and takes the stand that
/// fits `bounds`, and a reset takes the table's.
fn steered(
    mut stand: HeadsetStand,
    bounds: &TyBoundsF64,
    table: &mut bool,
    controls: &GalleryControls,
    eyes: &[HeadsetEye; 2],
    seconds: f64,
) -> HeadsetStand {
    let point = |eye: &HeadsetEye| {
        let [x, y, z] = eye.position.map(f64::from);

        TyVector3F64::new(x, y, z)
    };

    let head = (point(&eyes[0]) + point(&eyes[1])) / 2.0;
    let ahead = TyQuaternionF64::from_array(eyes[0].rotation.map(f64::from)) * -TyVector3F64::Z;

    if controls.reset || controls.resize {
        *table = controls.reset || !*table;

        stand = if *table {
            HeadsetStand::table(bounds)
        } else {
            HeadsetStand::life(bounds)
        };
    }

    let [across, along] = controls.walk.map(f64::from);
    let step = TyVector3F64::new(across, f64::from(controls.rise), -along);

    // A turn to the right goes clockwise from above.
    stand = stand
        .moved(step * SPEED * seconds)
        .turned(head, -f64::from(controls.turn) * TURN * seconds);

    let growth = GROWTH.powf(f64::from(controls.grow) * seconds);

    stand.grown(head + ahead * f64::from(controls.held), growth)
}

#[cfg(test)]
mod tests {
    use crate::{
        GalleryControls, HeadsetEye, HeadsetStand,
        model_gallery::{loads, steered},
    };
    use std::f64::consts::FRAC_PI_2;
    use ty_math::{TyBoundsF64, TyQuaternionF64, TyVector3F64};

    /// A stand at twice life size, a quarter turn into its scene.
    fn stand() -> HeadsetStand {
        HeadsetStand {
            origin: TyVector3F64::new(10.0, 0.0, 0.0),
            turn: FRAC_PI_2,
            scale: 2.0,
        }
    }

    /// The eyes of a head at `head` that has turned `turn` radians to its
    /// left.
    fn eyes(head: [f32; 3], turn: f64) -> [HeadsetEye; 2] {
        let rotation = TyQuaternionF64::from_rotation_y(turn);
        let right = (rotation * TyVector3F64::X * 0.03).as_vec3().to_array();

        [-1.0, 1.0].map(|side: f32| HeadsetEye {
            position: [0, 1, 2].map(|axis| head[axis] + side * right[axis]),
            rotation: rotation.to_array().map(|value| value as f32),
            tangents: [-1.0, 1.0, 1.0, -1.0],
        })
    }

    /// `stand` after a second of `controls` under a head at `head` turned
    /// `turn` to its left, with the model on the table where `table` is.
    fn steer(
        stand: HeadsetStand,
        table: &mut bool,
        controls: GalleryControls,
        head: [f32; 3],
        turn: f64,
    ) -> HeadsetStand {
        let bounds = bounds();

        steered(stand, &bounds, table, &controls, &eyes(head, turn), 1.0)
    }

    /// `stand()` after a second of `controls` under a head at `head` turned
    /// `turn` to its left.
    fn after(controls: GalleryControls, head: [f32; 3], turn: f64) -> HeadsetStand {
        steer(stand(), &mut true, controls, head, turn)
    }

    fn bounds() -> TyBoundsF64 {
        TyBoundsF64::new(TyVector3F64::ZERO, TyVector3F64::ONE)
    }

    fn close(a: TyVector3F64, b: TyVector3F64) -> bool {
        (a - b).length() < 1e-6
    }

    #[test]
    fn a_gallery_loads_the_wanted_model_unless_it_is_in_view() {
        // Nothing is in view at first.
        assert!(loads(0, false, None, None));

        // One load runs at a time.
        assert!(!loads(1, true, Some(0), None));

        // A step away and back wants the model still in view.
        assert!(!loads(0, false, Some(0), None));
        assert!(loads(1, false, Some(0), None));
    }

    #[test]
    fn a_gallery_leaves_a_model_whose_load_just_failed() {
        assert!(!loads(1, false, Some(0), Some(1)));

        // The next step moves past it.
        assert!(loads(2, false, Some(0), Some(1)));
    }

    #[test]
    fn a_walk_moves_the_wearer_the_way_the_stand_faces() {
        let walk = |walk, rise, turn| {
            let controls = GalleryControls {
                walk,
                rise,
                ..GalleryControls::default()
            };

            after(controls, [0.0; 3], turn)
        };

        // Full speed moves 1.5 m of the headset's a second, 3 m of this
        // scene's. The stand's quarter turn carries the headset's -Z to
        // the scene's -X and its +X to the scene's -Z.
        let ahead = walk([0.0, 1.0], 0.0, 0.0);
        assert!(close(ahead.origin, TyVector3F64::new(7.0, 0.0, 0.0)));

        let right = walk([1.0, 0.0], 0.0, 0.0);
        assert!(close(right.origin, TyVector3F64::new(10.0, 0.0, -3.0)));

        // A head turned a quarter to its left walks the same way.
        assert_eq!(walk([0.0, 1.0], 0.0, FRAC_PI_2), ahead);

        let up = walk([0.0; 2], -1.0, 0.0);
        assert!(close(up.origin, TyVector3F64::new(10.0, -3.0, 0.0)));

        // Half the speed moves half as far.
        let slow = walk([0.0, 0.5], 0.0, 0.0);
        assert!(close(slow.origin, TyVector3F64::new(8.5, 0.0, 0.0)));
    }

    #[test]
    fn a_turn_keeps_the_heads_place() {
        let point = TyVector3F64::new(0.5, 0.0, -1.0);

        // A second at full speed turns the wearer a quarter clockwise from
        // above.
        let turned = after(
            GalleryControls {
                turn: 1.0,
                ..GalleryControls::default()
            },
            [0.5, 0.0, -1.0],
            0.0,
        );
        assert!(turned.turn.abs() < 1e-12);
        assert!(close(turned.to_scene(point), stand().to_scene(point)));
    }

    #[test]
    fn a_trigger_grows_the_model_around_the_point_ahead() {
        let grow = |grow| {
            let controls = GalleryControls {
                grow,
                held: 1.0,
                ..GalleryControls::default()
            };

            after(controls, [0.0, 0.2, 0.0], 0.0)
        };

        let grown = grow(1.0);
        assert!((grown.scale - 0.5).abs() < 1e-12);

        let held = TyVector3F64::new(0.0, 0.2, -1.0);
        assert!(close(grown.to_scene(held), stand().to_scene(held)));

        assert!((grow(-1.0).scale - 8.0).abs() < 1e-12);
    }

    #[test]
    fn a_switch_goes_from_the_table_to_life_size_and_back() {
        let switch = GalleryControls {
            resize: true,
            ..GalleryControls::default()
        };

        let mut table = true;
        let life = steer(stand(), &mut table, switch, [0.0; 3], 0.0);
        assert_eq!(life, HeadsetStand::life(&bounds()));

        let back = steer(life, &mut table, switch, [0.0; 3], 0.0);
        assert_eq!(back, HeadsetStand::table(&bounds()));
    }

    #[test]
    fn a_reset_sets_the_model_back_on_the_table() {
        let reset = GalleryControls {
            reset: true,
            ..GalleryControls::default()
        };

        // A stand that has turned and grown at life size.
        let wandered = stand()
            .turned(TyVector3F64::ZERO, 0.5)
            .grown(TyVector3F64::ZERO, 3.0);
        let mut table = false;

        let back = steer(wandered, &mut table, reset, [0.0; 3], 0.0);
        assert_eq!(back, HeadsetStand::table(&bounds()));
        assert!(table);

        // A reset on the table stays there, with a switch or without.
        let both = GalleryControls {
            resize: true,
            ..reset
        };
        assert_eq!(steer(back, &mut table, both, [0.0; 3], 0.0), back);
        assert!(table);
    }
}
