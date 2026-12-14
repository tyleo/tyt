use crate::{Dependencies, ReadFile, Result, WriteFile};
use clap::Parser;
use image::{ImageFormat, ImageResult, RgbImage, RgbaImage};
use sky_json::{
    SkyJsonBackground, SkyJsonCube, SkyJsonFile, SkyJsonImage, SkyJsonMain, SkyJsonNames,
    SkyJsonRuntimeState, SkyJsonSky, SkyJsonSkySprite, SkyJsonSprite, SkyconfigJsonFile,
};
use skygen::{SkygenBackgroundKind, SkygenImage, generate_sky};
use std::{
    collections::BTreeMap,
    io::{Cursor, Error as IOError, ErrorKind},
    path::{Path, PathBuf},
    result::Result as StdResult,
};

/// The faces' file names, in the order +X, -X, +Y, -Y, +Z, -Z.
const FACE_NAMES: [&str; 6] = ["pos-x", "neg-x", "pos-y", "neg-y", "pos-z", "neg-z"];

/// Bakes a sky of a `.skyconfig.json` recipe into a `.sky.json` and the
/// PNGs it references.
#[derive(Clone, Debug, Parser)]
#[command(name = "bake")]
pub struct SkyDocBake {
    /// The `.skyconfig.json` recipe. Image paths in it resolve against its
    /// directory.
    #[arg(value_name = "input")]
    input: PathBuf,

    /// The sky's name in the recipe.
    #[arg(value_name = "sky", long)]
    sky: String,

    /// The `.sky.json` to write. Its PNGs go in a folder beside it with its
    /// name minus `.sky.json`. Defaults to `<sky>.sky.json` beside the recipe.
    #[arg(value_name = "output", long)]
    to: Option<PathBuf>,

    /// The sky's background: `cube`, six faces the recipe's face width wide,
    /// or `equirect`, one image four faces wide and two tall.
    #[arg(value_name = "background", long, default_value = "cube", value_parser = parse_background)]
    background: SkygenBackgroundKind,
}

impl SkyDocBake {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        let output = (self.to.clone())
            .unwrap_or_else(|| self.input.with_file_name(format!("{}.sky.json", self.sky)));

        bake(
            &dependencies,
            &self.input,
            &self.sky,
            self.background,
            &output,
        )
    }
}

/// Bakes the sky `sky` in the recipe at `input` on a background of `kind`
/// into `output` and the PNGs beside it. Errors before writing anything if
/// the recipe fails to load or generate.
fn bake(
    dependencies: &(impl ReadFile + WriteFile),
    input: &Path,
    sky: &str,
    kind: SkygenBackgroundKind,
    output: &Path,
) -> Result<()> {
    let folder = (output.file_name())
        .and_then(|name| name.to_str())
        .and_then(|name| name.strip_suffix(".sky.json"))
        .filter(|folder| !folder.is_empty())
        .ok_or_else(|| {
            IOError::new(
                ErrorKind::InvalidInput,
                format!("the output `{}` doesn't end in .sky.json", output.display()),
            )
        })?;

    let failed = |message: String| {
        IOError::new(
            ErrorKind::InvalidData,
            format!("the recipe `{}` {message}", input.display()),
        )
    };
    let bytes = (ReadFile::read_file(dependencies, input))
        .map_err(|error| failed(format!("failed to load: {error}")))?;
    let file: SkyconfigJsonFile = serde_json::from_slice(&bytes)
        .map_err(|error| failed(format!("failed to parse: {error}")))?;
    let directory = input.parent().unwrap_or(Path::new(""));
    let generated = generate_sky(&file, sky, kind, |path| {
        read_png(dependencies, &directory.join(path))
    })
    .map_err(|error| failed(format!("failed to bake: {error}")))?;

    let names = &file.main.runtime_state.names;
    let mut sprite_names = BTreeMap::new();

    for (name, &index) in &names.sprites {
        if let Some(at) = (generated.sprites.iter()).position(|sprite| sprite.sprite == index) {
            sprite_names.insert(name.clone(), at);
        }
    }

    let mut files: Vec<(String, Vec<u8>)> = Vec::new();

    let rgb = |pixels: &[[u8; 4]]| -> Vec<u8> {
        (pixels.iter())
            .flat_map(|pixel| [pixel[0], pixel[1], pixel[2]])
            .collect()
    };

    let face_width = generated.face_width;

    let background = match kind {
        SkygenBackgroundKind::Cube => {
            let area = (face_width * face_width) as usize;

            for (face, name) in generated.pixels.chunks_exact(area).zip(FACE_NAMES) {
                let image = RgbImage::from_raw(face_width, face_width, rgb(face))
                    .expect("a face holds its width squared pixels");
                files.push((
                    format!("{folder}/{name}.png"),
                    png(|cursor| image.write_to(cursor, ImageFormat::Png))?,
                ));
            }

            SkyJsonBackground::Cube(SkyJsonCube {
                pos_x: 0,
                neg_x: 1,
                pos_y: 2,
                neg_y: 3,
                pos_z: 4,
                neg_z: 5,
            })
        }

        SkygenBackgroundKind::Equirect => {
            let image = RgbImage::from_raw(4 * face_width, 2 * face_width, rgb(&generated.pixels))
                .expect("an equirect holds four faces by two");
            files.push((
                format!("{folder}/equirect.png"),
                png(|cursor| image.write_to(cursor, ImageFormat::Png))?,
            ));

            SkyJsonBackground::Equirect { image: 0 }
        }
    };

    let first_sprite = files.len();

    for (at, sprite) in generated.sprites.iter().enumerate() {
        let name = (sprite_names.iter())
            .find(|&(_, &named)| named == at)
            .map(|(name, _)| name.clone())
            .unwrap_or_else(|| format!("sprite-{}", sprite.sprite));
        let rgba: Vec<u8> = sprite.image.pixels.iter().flatten().copied().collect();
        let image = RgbaImage::from_raw(sprite.image.width, sprite.image.height, rgba)
            .expect("a sprite holds its side squared pixels");
        files.push((
            format!("{folder}/{name}.png"),
            png(|cursor| image.write_to(cursor, ImageFormat::Png))?,
        ));
    }

    let document = SkyJsonFile {
        version: SkyJsonFile::VERSION,
        main: SkyJsonMain {
            runtime_state: SkyJsonRuntimeState {
                images: (files.iter())
                    .map(|(path, _)| SkyJsonImage { path: path.clone() })
                    .collect(),
                backgrounds: vec![background],
                sprites: (generated.sprites.iter().enumerate())
                    .map(|(at, sprite)| SkyJsonSprite {
                        image: first_sprite + at,
                        width: sprite.width,
                    })
                    .collect(),
                skies: vec![SkyJsonSky {
                    background: 0,
                    strength: generated.strength,
                    sprites: (generated.placements.iter())
                        .map(|placement| SkyJsonSkySprite {
                            sprite: placement.sprite,
                            rotation: placement.rotation,
                        })
                        .collect(),
                }],
                names: SkyJsonNames {
                    skies: BTreeMap::from([(sky.to_owned(), 0)]),
                    sprites: sprite_names,
                },
            },
        },
    };

    let json = serde_json::to_string_pretty(&document).expect("a sky document serializes") + "\n";
    let base = output.parent().unwrap_or(Path::new(""));

    for (path, bytes) in &files {
        WriteFile::write_file(dependencies, &base.join(path), bytes)?;
    }

    Ok(WriteFile::write_file(
        dependencies,
        output,
        json.as_bytes(),
    )?)
}

/// The kind of background `text` names, for `--background`.
fn parse_background(text: &str) -> StdResult<SkygenBackgroundKind, String> {
    match text {
        "cube" => Ok(SkygenBackgroundKind::Cube),
        "equirect" => Ok(SkygenBackgroundKind::Equirect),
        _ => Err(format!("`{text}` is not `cube` or `equirect`")),
    }
}

/// The image at `path` read as a PNG, with a message on failure.
fn read_png(files: &impl ReadFile, path: &Path) -> StdResult<SkygenImage, String> {
    let bytes = ReadFile::read_file(files, path).map_err(|error| error.to_string())?;
    let image = image::load_from_memory_with_format(&bytes, ImageFormat::Png)
        .map_err(|error| format!("it failed to load as a PNG: {error}"))?
        .into_rgba8();

    Ok(SkygenImage {
        width: image.width(),
        height: image.height(),
        pixels: image.pixels().map(|pixel| pixel.0).collect(),
    })
}

/// The bytes `write` encodes.
fn png(write: impl FnOnce(&mut Cursor<Vec<u8>>) -> ImageResult<()>) -> Result<Vec<u8>> {
    let mut cursor = Cursor::new(Vec::new());
    write(&mut cursor)
        .map_err(|error| IOError::other(format!("a PNG failed to encode: {error}")))?;

    Ok(cursor.into_inner())
}

#[cfg(test)]
mod tests {
    use crate::{DependenciesImpl, commands::sky_doc::sky_doc_bake::bake};
    use image::{ImageFormat, Rgba, RgbaImage};
    use serde_json::json;
    use sky_json::{SkyJsonFile, validation::validate_sky_json_file};
    use skygen::SkygenBackgroundKind;
    use std::fs;
    use tempfile::TempDir;

    /// A new directory holding `noon.skyconfig.json`, whose sky `noon`
    /// places a painted sun and a hand-drawn moon from `moon.png`.
    fn recipe() -> TempDir {
        let directory = TempDir::new().unwrap();

        RgbaImage::from_pixel(2, 2, Rgba([200, 200, 190, 255]))
            .save_with_format(directory.path().join("moon.png"), ImageFormat::Png)
            .unwrap();

        let recipe = json!({
            "version": 1,
            "main": { "runtimeState": {
                "bases": [{
                    "stops": [{ "at": -90, "color": "#1e2b25" }, { "at": 90, "color": "#2b5fae" }],
                    "haze": { "color": "#b5ccd3", "height": 5, "strength": 0.55 }
                }],
                "layers": [],
                "sprites": [
                    { "kind": "disc", "side": 3, "colors": ["#fffdf0", "#ffe9c8", "#f4c784"] },
                    { "kind": "image", "path": "moon.png" }
                ],
                "skies": [{
                    "face": 4,
                    "base": 0,
                    "layers": [],
                    "light": { "azimuth": 50, "elevation": 40, "color": "#fffdf0" },
                    "sprites": [
                        { "sprite": 0, "azimuth": 50, "elevation": 40 },
                        { "sprite": 1, "azimuth": 230, "elevation": 20 }
                    ],
                    "palette": { "kind": "fit", "count": 8 },
                    "dither": 0,
                    "strays": true,
                    "strength": 1
                }],
                "names": { "skies": { "noon": 0 }, "sprites": { "sun": 0 } }
            } }
        });
        fs::write(
            directory.path().join("noon.skyconfig.json"),
            recipe.to_string(),
        )
        .unwrap();

        directory
    }

    #[test]
    fn a_bake_writes_the_sky_and_its_images_beside_it() {
        let directory = recipe();
        let input = directory.path().join("noon.skyconfig.json");
        let output = directory.path().join("out/noon-sky.sky.json");

        bake(
            &DependenciesImpl,
            &input,
            "noon",
            SkygenBackgroundKind::Cube,
            &output,
        )
        .unwrap();

        let document: SkyJsonFile = serde_json::from_slice(&fs::read(&output).unwrap()).unwrap();
        validate_sky_json_file(&document).unwrap();

        let state = &document.main.runtime_state;
        let paths: Vec<&str> = state
            .images
            .iter()
            .map(|image| image.path.as_str())
            .collect();
        assert_eq!(
            paths,
            [
                "noon-sky/pos-x.png",
                "noon-sky/neg-x.png",
                "noon-sky/pos-y.png",
                "noon-sky/neg-y.png",
                "noon-sky/pos-z.png",
                "noon-sky/neg-z.png",
                "noon-sky/sun.png",
                "noon-sky/sprite-1.png",
            ]
        );
        assert_eq!(state.names.skies["noon"], 0);
        assert_eq!(state.names.sprites["sun"], 0);
        assert_eq!(state.sprites[1].image, 7);
        assert_eq!(state.skies[0].sprites.len(), 2);

        let face = image::open(directory.path().join("out/noon-sky/neg-z.png")).unwrap();
        assert_eq!((face.width(), face.height()), (4, 4));

        let moon = image::open(directory.path().join("out/noon-sky/sprite-1.png")).unwrap();
        assert_eq!(moon.to_rgba8().get_pixel(0, 0), &Rgba([200, 200, 190, 255]));
    }

    #[test]
    fn a_bad_bake_errors_and_writes_nothing() {
        let directory = recipe();
        let input = directory.path().join("noon.skyconfig.json");

        let error = bake(
            &DependenciesImpl,
            &input,
            "dusk",
            SkygenBackgroundKind::Cube,
            &directory.path().join("dusk.sky.json"),
        )
        .unwrap_err()
        .to_string();
        assert!(
            error.contains("names no sky `dusk`, only `noon`"),
            "{error}"
        );
        assert!(!directory.path().join("dusk.sky.json").exists());

        let error = bake(
            &DependenciesImpl,
            &input,
            "noon",
            SkygenBackgroundKind::Cube,
            &directory.path().join("noon.json"),
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("doesn't end in .sky.json"), "{error}");

        fs::remove_file(directory.path().join("moon.png")).unwrap();
        let error = bake(
            &DependenciesImpl,
            &input,
            "noon",
            SkygenBackgroundKind::Cube,
            &directory.path().join("noon.sky.json"),
        )
        .unwrap_err()
        .to_string();
        assert!(
            error.contains("the image `moon.png` failed to read"),
            "{error}"
        );
    }
}
