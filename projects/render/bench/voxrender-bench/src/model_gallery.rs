use crate::{
    BoxView, Error, GalleryControls, HeadsetEye, HeadsetStand, HeadsetView, ModelTiles, Result,
    ViewOptions, ViewTarget, look_step,
};
use std::{
    f64::consts::FRAC_PI_2,
    fs,
    io::Result as IOResult,
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
    time::Instant,
};
use ty_math::{TyBoundsF64, TyQuaternionF64, TyVector3F64};
use wgpu::{Color, CommandEncoder, Device, Queue, TextureFormat};

/// The meters a second the wearer moves at full speed, in the headset's
/// meters.
const SPEED: f64 = 1.5;

/// The radians a second the wearer turns and tips at full speed.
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
/// before the wearer. It loads on a separate thread while the model before
/// it stays in view under a dimmed sky.
pub struct ModelGallery {
    device: Device,

    queue: Queue,

    format: TextureFormat,

    size: [u32; 2],

    /// How each model's view draws.
    options: ViewOptions,

    directory: PathBuf,

    /// The models' documents, in the order of their paths.
    paths: Vec<PathBuf>,

    shown: Option<Shown>,

    /// The index of the model the wearer last asked for.
    wanted: usize,

    /// The index of the model on the loading thread, and where its result
    /// lands.
    loading: Option<(usize, Receiver<Loaded>)>,

    /// The index of the model whose load last ended, in view or failed.
    settled: Option<usize>,
}

/// A model in view.
struct Shown {
    view: HeadsetView,

    bounds: TyBoundsF64,

    /// Whether the last switch set the model on the table.
    table: bool,

    /// The model's index among the gallery's.
    index: usize,
}

/// What a loading thread sends back: the model's view on its table, its
/// bounds, and the seconds its tiles and then its view took, or why the
/// load failed.
type Loaded = Result<(HeadsetView, TyBoundsF64, [f64; 2])>;

impl ModelGallery {
    /// The format of the depth a pass that draws the gallery clears to
    /// zero.
    pub const DEPTH: TextureFormat = HeadsetView::DEPTH;

    /// Lists the `.voxj` and `.voxjz` documents under `directory` and
    /// starts loading the first for a two-layer target of `format` whose
    /// width and height are `size`. With `first`, the gallery starts at the
    /// first document whose path under `directory` holds that text. Each
    /// model's view draws as `options` say, and keeps coarser copies where
    /// their detail is over zero. Errors if the directory does not list,
    /// holds no document, or holds none with `first` in its path.
    pub fn new(
        device: &Device,
        queue: &Queue,
        directory: &Path,
        first: Option<&str>,
        format: TextureFormat,
        size: [u32; 2],
        options: ViewOptions,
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
            device: device.clone(),
            queue: queue.clone(),
            format,
            size,
            options,
            directory: directory.to_owned(),
            paths,
            shown: None,
            wanted: 0,
            loading: None,
            settled: None,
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

    /// Does what `controls` ask, takes a model that finished loading, and
    /// readies the next draw for `eyes`, left then right, `seconds` after
    /// the last. Returns the line that reports such a model, or why it
    /// failed to load.
    pub fn prepare(
        &mut self,
        controls: &GalleryControls,
        eyes: &[HeadsetEye; 2],
        seconds: f64,
    ) -> Option<String> {
        let count = i64::try_from(self.paths.len()).expect("a gallery's models number under 2^63");
        let wanted = i64::try_from(self.wanted).expect("an index is under the count");

        self.wanted = usize::try_from((wanted + i64::from(controls.step)).rem_euclid(count))
            .expect("a remainder is under the count");

        let line = self.land();

        if self.loading.is_none() && self.settled != Some(self.wanted) {
            self.load();
        }

        if let Some(shown) = &mut self.shown {
            shown.view.stand = steered(
                shown.view.stand,
                &shown.bounds,
                &mut shown.table,
                controls,
                eyes,
                seconds.min(STEP),
            );

            shown.view.prepare(&self.queue, eyes);
        }

        line
    }

    /// Encodes a frame of the model in view over `target`, under a sky
    /// dimmed while the next model loads. Before the first model lands, the
    /// frame clears the target to gray.
    pub fn encode(&self, encoder: &mut CommandEncoder, target: &ViewTarget<'_>) {
        let Some(shown) = &self.shown else {
            target.begin(encoder, "eyes", Some(EMPTY), true);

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

        shown.view.encode(encoder, target, clear);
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
        let device = self.device.clone();
        let queue = self.queue.clone();
        let path = self.paths[self.wanted].clone();
        let format = self.format;
        let size = self.size;
        let options = self.options;

        thread::spawn(move || {
            let start = Instant::now();

            let glass = BoxView::draws_glass(&device);

            let loaded = ModelTiles::load(&path, glass, options.detail > 0.0).and_then(|model| {
                let tiled = start.elapsed().as_secs_f64();

                let boxes = BoxView::new(
                    &device,
                    &queue,
                    &model.tiles,
                    model.bloom,
                    format,
                    size,
                    &options,
                )?;

                let view = HeadsetView::new(boxes, HeadsetStand::table(&model.bounds));

                Ok((
                    view,
                    model.bounds,
                    [tiled, start.elapsed().as_secs_f64() - tiled],
                ))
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
        self.settled = Some(index);

        let name = self.name(index);
        let place = format!("{} of {}", index + 1, self.paths.len());

        match loaded {
            Ok((view, bounds, [tiled, viewed])) => {
                if index == self.wanted {
                    self.shown = Some(Shown {
                        view,
                        bounds,
                        table: true,
                        index,
                    });
                }

                Some(format!(
                    "{place} {name}: loaded in {:.0} ms, its tiles in {:.0} ms",
                    (tiled + viewed) * 1e3,
                    tiled * 1e3
                ))
            }

            // The model before stays in view, and the next step moves past
            // the one that failed.
            Err(error) => Some(format!("{place} {name}: {error}")),
        }
    }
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

/// `stand` as `controls` leave it after `seconds`. It turns, tips, and
/// grows about the head between `eyes`, and it tips about the level line
/// to that head's right. A switch flips `table` and takes the stand that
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
    let angle = TURN * seconds;

    // A push to the head's right walks along the line the stand tips about.
    let right = TyVector3F64::from_array(look_step(eyes[0].rotation, 1.0, 0.0).map(f64::from));

    // A turn to the right goes clockwise from above.
    stand = stand
        .moved(step * SPEED * seconds)
        .turned(head, -f64::from(controls.turn) * angle)
        .tipped(head, right, f64::from(controls.tip) * angle);

    let growth = GROWTH.powf(f64::from(controls.grow) * seconds);

    stand.grown(head + ahead * f64::from(controls.held), growth)
}

#[cfg(test)]
mod tests {
    use crate::{GalleryControls, HeadsetEye, HeadsetStand, model_gallery::steered};
    use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};
    use ty_math::{TyBoundsF64, TyQuaternionF64, TyVector3F64};

    /// A stand at twice life size, a quarter turn into its scene.
    fn stand() -> HeadsetStand {
        HeadsetStand {
            origin: TyVector3F64::new(10.0, 0.0, 0.0),
            rotation: TyQuaternionF64::from_rotation_y(FRAC_PI_2),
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

    /// `stand()` after a second of `controls` under a head at `head` turned
    /// `turn` to its left.
    fn after(controls: GalleryControls, head: [f32; 3], turn: f64) -> HeadsetStand {
        steered(
            stand(),
            &bounds(),
            &mut true,
            &controls,
            &eyes(head, turn),
            1.0,
        )
    }

    fn bounds() -> TyBoundsF64 {
        TyBoundsF64::new(TyVector3F64::ZERO, TyVector3F64::ONE)
    }

    fn close(a: TyVector3F64, b: TyVector3F64) -> bool {
        (a - b).length() < 1e-6
    }

    #[test]
    fn a_walk_moves_the_wearer_the_way_the_stand_faces() {
        // Full speed moves 1.5 m of the headset's a second, 3 m of this
        // scene's. The stand's quarter turn carries the headset's -Z to
        // the scene's -X and its +X to the scene's -Z.
        let ahead = after(
            GalleryControls {
                walk: [0.0, 1.0],
                ..GalleryControls::default()
            },
            [0.0; 3],
            0.0,
        );
        assert!(close(ahead.origin, TyVector3F64::new(7.0, 0.0, 0.0)));

        let right = after(
            GalleryControls {
                walk: [1.0, 0.0],
                ..GalleryControls::default()
            },
            [0.0; 3],
            0.0,
        );
        assert!(close(right.origin, TyVector3F64::new(10.0, 0.0, -3.0)));

        // A head turned a quarter to its left walks the same way.
        let turned = after(
            GalleryControls {
                walk: [0.0, 1.0],
                ..GalleryControls::default()
            },
            [0.0; 3],
            FRAC_PI_2,
        );
        assert_eq!(turned, ahead);

        let up = after(
            GalleryControls {
                rise: -1.0,
                ..GalleryControls::default()
            },
            [0.0; 3],
            0.0,
        );
        assert!(close(up.origin, TyVector3F64::new(10.0, -3.0, 0.0)));

        // Half the speed moves half as far.
        let slow = after(
            GalleryControls {
                walk: [0.0, 0.5],
                ..GalleryControls::default()
            },
            [0.0; 3],
            0.0,
        );
        assert!(close(slow.origin, TyVector3F64::new(8.5, 0.0, 0.0)));
    }

    #[test]
    fn a_turn_and_a_tip_keep_the_heads_place() {
        let head = [0.5, 0.0, -1.0];
        let point = TyVector3F64::new(0.5, 0.0, -1.0);

        // A second at full speed turns the wearer a quarter clockwise from
        // above.
        let turned = after(
            GalleryControls {
                turn: 1.0,
                ..GalleryControls::default()
            },
            head,
            0.0,
        );
        assert!(close(turned.rotation * -TyVector3F64::Z, -TyVector3F64::Z));
        assert!(close(turned.rotation * TyVector3F64::Y, TyVector3F64::Y));
        assert!(close(turned.to_scene(point), stand().to_scene(point)));

        // Half speed tips the stand's -Z, which heads for the scene's -X,
        // an eighth of a turn up.

        let tipped = after(
            GalleryControls {
                tip: 0.5,
                ..GalleryControls::default()
            },
            head,
            0.0,
        );
        assert!(close(
            tipped.rotation * -TyVector3F64::Z,
            TyVector3F64::new(-FRAC_PI_4.cos(), FRAC_PI_4.sin(), 0.0)
        ));
        assert!(close(tipped.to_scene(point), stand().to_scene(point)));

        // A walk ahead from a tipped stand climbs.
        let climbed = steered(
            tipped,
            &bounds(),
            &mut true,
            &GalleryControls {
                walk: [0.0, 1.0],
                ..GalleryControls::default()
            },
            &eyes(head, 0.0),
            1.0,
        );
        let step = climbed.origin - tipped.origin;
        assert!(close(
            step,
            TyVector3F64::new(-FRAC_PI_4.cos(), FRAC_PI_4.sin(), 0.0) * 3.0
        ));
    }

    #[test]
    fn a_tip_lifts_the_way_the_head_faces() {
        // A head turned a quarter to its left faces the stand's -X, which
        // heads for the scene's +Z, and has the stand's -Z to its right.
        let tip = GalleryControls {
            tip: 0.5,
            ..GalleryControls::default()
        };
        let tipped = after(tip, [0.0; 3], FRAC_PI_2);
        assert!(close(
            tipped.rotation * -TyVector3F64::X,
            TyVector3F64::new(0.0, FRAC_PI_4.sin(), FRAC_PI_4.cos())
        ));
        assert!(close(
            tipped.rotation * -TyVector3F64::Z,
            stand().rotation * -TyVector3F64::Z
        ));

        // A quarter turn to the right goes about the wearer's upright. It
        // brings the level line that lay to the head's right ahead of the
        // head, and the stand leans as far as it did.
        let turned = steered(
            tipped,
            &bounds(),
            &mut true,
            &GalleryControls {
                turn: 1.0,
                ..GalleryControls::default()
            },
            &eyes([0.0; 3], FRAC_PI_2),
            1.0,
        );
        assert!(close(turned.rotation * -TyVector3F64::X, -TyVector3F64::X));
        assert!(((turned.rotation * TyVector3F64::Y).y - FRAC_PI_4.cos()).abs() < 1e-6);
    }

    #[test]
    fn a_trigger_grows_the_model_around_the_point_ahead() {
        let grown = after(
            GalleryControls {
                grow: 1.0,
                held: 1.0,
                ..GalleryControls::default()
            },
            [0.0, 0.2, 0.0],
            0.0,
        );
        assert!((grown.scale - 0.5).abs() < 1e-12);

        let held = TyVector3F64::new(0.0, 0.2, -1.0);
        assert!(close(grown.to_scene(held), stand().to_scene(held)));

        let shrunk = after(
            GalleryControls {
                grow: -1.0,
                held: 1.0,
                ..GalleryControls::default()
            },
            [0.0, 0.2, 0.0],
            0.0,
        );
        assert!((shrunk.scale - 8.0).abs() < 1e-12);
    }

    #[test]
    fn a_switch_goes_from_the_table_to_life_size_and_back() {
        let switch = GalleryControls {
            resize: true,
            ..GalleryControls::default()
        };

        let mut table = true;
        let mut step = |stand| {
            steered(
                stand,
                &bounds(),
                &mut table,
                &switch,
                &eyes([0.0; 3], 0.0),
                1.0,
            )
        };

        let life = step(stand());
        assert_eq!(life, HeadsetStand::life(&bounds()));
        assert_eq!(step(life), HeadsetStand::table(&bounds()));
    }

    #[test]
    fn a_reset_sets_the_model_back_on_the_table() {
        let reset = GalleryControls {
            reset: true,
            ..GalleryControls::default()
        };

        // A stand that has moved, turned, tipped, and grown at life size.
        let wandered = stand()
            .tipped(TyVector3F64::ZERO, TyVector3F64::X, 0.5)
            .grown(TyVector3F64::ZERO, 3.0);
        let mut table = false;

        let back = steered(
            wandered,
            &bounds(),
            &mut table,
            &reset,
            &eyes([0.0; 3], 0.0),
            1.0,
        );
        assert_eq!(back, HeadsetStand::table(&bounds()));
        assert!(table);

        // A reset on the table stays there, with a switch or without.
        let both = GalleryControls {
            resize: true,
            ..reset
        };
        let again = steered(
            back,
            &bounds(),
            &mut table,
            &both,
            &eyes([0.0; 3], 0.0),
            1.0,
        );
        assert_eq!(again, back);
        assert!(table);
    }
}
