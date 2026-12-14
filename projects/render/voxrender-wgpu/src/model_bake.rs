use crate::{
    BakeHead, BakeReader, BakeWriter, BoxView, Error, Gpu, ModelLook, ModelTiles, Result,
    StaleBake, ViewLights, ViewOptions, model_rig,
};
use std::{
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
};
use ty_math::{TyBoundsF64, TyVector3F64};
use voxrender::RenderView;
use wgpu::TextureFormat;

/// How far apart two unit directions toward a sun lie and still count as
/// one. Two devices round a rig's sun apart by less.
const SUN: f64 = 1.0e-9;

/// The width and height of the target of the view a bake builds, which
/// draws no frame.
const SIZE: [u32; 2] = [64, 64];

/// A model's baked file, opened: what a load of the model's document
/// builds, written once for later loads to read in place of the build. The
/// file holds the model's tiles, each placement's lit words as the shadow
/// fill leaves them, and the quads the model's view traces.
///
/// A file serves a load while all of these hold:
///
/// 1. The file holds the version of the format this build reads
/// 2. The model's document holds the bytes it held at the bake
/// 3. The file's scene keeps glass as the load's device draws it, and
///    coarser copies as the load's view draws them
/// 4. The rig's sun lies where it lay at the bake
///
/// Any other file is stale. The format carries no promise from one
/// version to the next: a build reads the files it writes.
pub struct ModelBake {
    /// The model as the file holds it. Its objects keep no casters.
    model: ModelTiles,

    reader: BakeReader,
}

impl ModelBake {
    /// Where the baked file of the model at `model` lies: beside the
    /// model, under the model's name with `.bake` after it.
    pub fn path(model: &Path) -> PathBuf {
        let mut path = OsString::from(model);

        path.push(".bake");

        PathBuf::from(path)
    }

    /// Opens the baked file of the model at `model` and reads its scene,
    /// or gives `None` for a model with no baked file. `glass`, `coarser`,
    /// and `look` say what the load's scene keeps and stands under, as
    /// [`ModelTiles::load`] takes them. Errors with [`Error::StaleBake`] for
    /// a stale file, if the file or the model's document does not read, and
    /// if `look` does.
    pub fn open(
        model: &Path,
        glass: bool,
        coarser: bool,
        look: ModelLook<'_>,
    ) -> Result<Option<Self>> {
        let path = Self::path(model);

        let Some(mut reader) = BakeReader::open(&path)? else {
            return Ok(None);
        };

        let head = *reader.head();

        let stale = |stale| -> Result<Option<Self>> {
            Err(Error::StaleBake {
                path: path.clone(),
                stale,
            })
        };

        if head.version != BakeHead::VERSION {
            return stale(StaleBake::Version { held: head.version });
        }

        reader.check_whole()?;

        if (head.glass != 0) != glass {
            return stale(StaleBake::Glass { held: !glass });
        }

        if (head.coarser != 0) != coarser {
            return stale(StaleBake::Coarser { held: !coarser });
        }

        let document = fs::read(model).map_err(|error| Error::model(model, error))?;

        if (head.model_bytes, head.model_key) != (document.len() as u64, content_key(&document)) {
            return stale(StaleBake::Model);
        }

        drop(document);

        let [x, y, z, across, up, along] = head.bounds;

        let bounds = TyBoundsF64::new(
            TyVector3F64::new(x, y, z),
            TyVector3F64::new(across, up, along),
        );

        let (view, rig, bloom) = model_rig(model, &bounds, look)?;
        let lights: Vec<_> = rig.iter_lights().map(|(_, light)| *light).collect();
        let sun = ViewLights::new(&lights).sun.map(|(toward, _)| toward);

        if !sun.is_some_and(|sun| sun.abs_diff_eq(TyVector3F64::from_array(head.sun), SUN)) {
            return stale(StaleBake::Sun);
        }

        let mut tiles = reader.scene()?;

        tiles.set_rig(&rig);

        Ok(Some(ModelBake {
            model: ModelTiles {
                tiles,
                bounds,
                view,
                bloom,
            },
            reader,
        }))
    }

    /// The world bounds of the model's live voxels.
    pub fn bounds(&self) -> TyBoundsF64 {
        self.model.bounds
    }

    /// vxl's hero view of the model for a square image.
    pub fn view(&self) -> RenderView {
        self.model.view
    }

    /// Builds the view of the model as [`BoxView::new`] does under the
    /// model's bloom, with the lit words and the quads the file holds.
    /// Errors as `BoxView::new` does, and if the file does not read.
    pub fn boxes(
        &mut self,
        gpu: &Gpu,
        format: TextureFormat,
        size: [u32; 2],
        options: &ViewOptions,
    ) -> Result<BoxView> {
        BoxView::of_parts(
            gpu,
            &self.model.tiles,
            self.model.bloom,
            format,
            size,
            options,
            &mut self.reader,
        )
    }

    /// Builds the model at `model` and its view on `gpu` as a load under
    /// `look` does, and writes them as the model's baked file. The scene
    /// keeps glass where the device draws it, and coarser copies with
    /// `coarser`. The file holds quads where the device traces rays.
    /// Returns the file's bytes. Errors as [`ModelTiles::load`] and
    /// [`BoxView::new`] do, and if the file does not write.
    pub fn write(gpu: &Gpu, model: &Path, coarser: bool, look: ModelLook<'_>) -> Result<u64> {
        let glass = BoxView::draws_glass(&gpu.device);

        let document = fs::read(model).map_err(|error| Error::model(model, error))?;

        let (model_bytes, model_key) = (document.len() as u64, content_key(&document));
        let built = ModelTiles::of_document(model, document, glass, coarser, look)?;
        let lights = ViewLights::new(&built.tiles.lights);
        let (toward, _) = lights.sun.ok_or(Error::NoSun)?;
        let [x, y, z] = built.bounds.center.to_array();
        let [across, up, along] = built.bounds.extents.to_array();

        let head = BakeHead {
            magic: BakeHead::MAGIC,
            version: BakeHead::VERSION,
            glass: u32::from(glass),
            coarser: u32::from(coarser),
            quad_kind: BakeHead::NO_QUADS,
            model_bytes,
            model_key,
            bounds: [x, y, z, across, up, along],
            sun: toward.to_array(),
            bytes: 0,
            lit_start: 0,
            quad_start: 0,
        };

        let mut writer = BakeWriter::new(&Self::path(model), head, &built.tiles)?;

        BoxView::of_parts(
            gpu,
            &built.tiles,
            built.bloom,
            TextureFormat::Rgba8UnormSrgb,
            SIZE,
            &ViewOptions::default(),
            &mut writer,
        )?;

        writer.finish()
    }
}

/// A key of `bytes` that other bytes almost never share: FNV-1a over 8
/// bytes at a step, with each step's high bits folded into its low ones.
fn content_key(bytes: &[u8]) -> u64 {
    let mut key: u64 = 0xcbf2_9ce4_8422_2325;

    let mut step = |value: u64| {
        key = (key ^ value).wrapping_mul(0x0100_0000_01b3);
        key ^= key >> 32;
    };

    let mut chunks = bytes.chunks_exact(8);

    for chunk in &mut chunks {
        step(u64::from_le_bytes(
            chunk.try_into().expect("a chunk holds eight bytes"),
        ));
    }

    for &byte in chunks.remainder() {
        step(u64::from(byte));
    }

    key
}

#[cfg(test)]
mod tests {
    use crate::{
        BakeHead, BakeWriter, Error, ModelBake, StaleBake, TileScene, ViewLights,
        fixtures::bench_scenes, model_bake::content_key, model_rig,
    };
    use std::{
        env, fs,
        path::{Path, PathBuf},
        process,
    };
    use ty_math::{TyBoundsF64, TyVector3F64};

    /// A folder for a test's model, which no other test or process takes.
    fn folder(name: &str) -> PathBuf {
        let folder = env::temp_dir().join(format!("voxrender-bench-{}-{name}", process::id()));

        fs::create_dir_all(&folder).unwrap();

        folder
    }

    /// Writes a document of `bytes` at `model` and the baked file of a
    /// bench scene beside it, as a bake of the document would. `change`
    /// alters the file's head first.
    fn bake(model: &Path, bytes: &[u8], change: impl Fn(&mut BakeHead)) {
        let (_, scene) = bench_scenes().swap_remove(0);
        let tiles = TileScene::of(&scene, true, true).unwrap();
        let bounds = TyBoundsF64::new(TyVector3F64::ZERO, TyVector3F64::ONE);
        let (_, rig, _) = model_rig(model, &bounds, &|_, _| Ok(None)).unwrap();
        let lights: Vec<_> = rig.iter_lights().map(|(_, light)| *light).collect();
        let (sun, _) = ViewLights::new(&lights).sun.unwrap();

        let mut head = BakeHead {
            magic: BakeHead::MAGIC,
            version: BakeHead::VERSION,
            glass: 1,
            coarser: 1,
            quad_kind: BakeHead::NO_QUADS,
            model_bytes: bytes.len() as u64,
            model_key: content_key(bytes),
            bounds: [0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            sun: sun.to_array(),
            bytes: 0,
            lit_start: 0,
            quad_start: 0,
        };

        change(&mut head);
        fs::write(model, bytes).unwrap();

        (BakeWriter::new(&ModelBake::path(model), head, &tiles).unwrap())
            .finish()
            .unwrap();
    }

    /// Why the baked file of `model` is stale for a scene that keeps
    /// `glass` and `coarser`.
    fn stale(model: &Path, glass: bool, coarser: bool) -> StaleBake {
        match ModelBake::open(model, glass, coarser, &|_, _| Ok(None)) {
            Err(Error::StaleBake { stale, .. }) => stale,
            Err(error) => panic!("the file failed: {error}"),
            Ok(_) => panic!("the file is not stale"),
        }
    }

    #[test]
    fn a_current_file_opens_and_a_model_with_none_gives_none() {
        let folder = folder("current");
        let model = folder.join("model.voxj");

        fs::write(&model, b"a document").unwrap();

        assert!(
            ModelBake::open(&model, true, true, &|_, _| Ok(None))
                .unwrap()
                .is_none()
        );

        bake(&model, b"a document", |_| ());

        let opened = ModelBake::open(&model, true, true, &|_, _| Ok(None))
            .unwrap()
            .unwrap();

        assert_eq!(
            opened.bounds(),
            TyBoundsF64::new(TyVector3F64::ZERO, TyVector3F64::ONE)
        );

        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_file_is_stale_for_a_scene_that_keeps_other_parts() {
        let folder = folder("parts");
        let model = folder.join("model.voxj");

        bake(&model, b"a document", |_| ());

        assert_eq!(stale(&model, false, true), StaleBake::Glass { held: true });
        assert_eq!(
            stale(&model, true, false),
            StaleBake::Coarser { held: true }
        );

        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_file_is_stale_once_its_document_changes() {
        let folder = folder("document");
        let model = folder.join("model.voxj");

        bake(&model, b"a document", |_| ());
        fs::write(&model, b"b document").unwrap();

        assert_eq!(stale(&model, true, true), StaleBake::Model);

        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_file_of_another_version_is_stale() {
        let folder = folder("version");
        let model = folder.join("model.voxj");

        bake(&model, b"a document", |head| head.version += 1);

        assert_eq!(
            stale(&model, true, true),
            StaleBake::Version {
                held: BakeHead::VERSION + 1
            }
        );

        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_file_is_stale_once_the_sun_moves() {
        let folder = folder("sun");
        let model = folder.join("model.voxj");

        bake(&model, b"a document", |head| head.sun[0] += 1.0e-6);

        assert_eq!(stale(&model, true, true), StaleBake::Sun);

        // Two devices' rounding leaves the file current.
        bake(&model, b"a document", |head| head.sun[0] += 1.0e-12);

        assert!(
            ModelBake::open(&model, true, true, &|_, _| Ok(None))
                .unwrap()
                .is_some()
        );

        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_baked_file_lies_beside_its_model() {
        assert_eq!(
            ModelBake::path(Path::new("models/valley.voxjz")),
            Path::new("models/valley.voxjz.bake")
        );
    }

    #[test]
    fn a_key_changes_with_any_byte() {
        let bytes: Vec<u8> = (0..=255).cycle().take(1000).collect();
        let key = content_key(&bytes);

        for at in [0, 7, 8, 500, 991, 992, 999] {
            let mut changed = bytes.clone();

            changed[at] ^= 0x80;

            assert_ne!(content_key(&changed), key, "byte {at}");
        }

        // A zero byte more or less changes the key too.
        assert_ne!(content_key(&[0; 8]), content_key(&[0; 9]));
        assert_ne!(content_key(&[]), content_key(&[0]));
    }
}
