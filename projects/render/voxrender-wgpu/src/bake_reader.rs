use crate::{
    BObjectTile, BakeHead, CellBox, Error, GlassTile, GlassTiles, Gpu, LitLayout, MaskTile,
    ObjectQuads, ObjectTiles, Result, TileBox, TileMasks, TilePlacement, TileScene, ViewParts,
    lit_runs, tile_quads,
};
use branded_id::{IdVec, UsizeId};
use bytemuck::{Pod, Zeroable};
use std::{
    fs::File,
    io::{BufReader, Error as IOError, ErrorKind, Read, Result as IOResult, Seek, SeekFrom},
    path::{Path, PathBuf},
};
use ty_math::{
    TyLinSrgbF64, TyLinSrgbaF64, TyQuaternionF64, TyTransformF64, TyVector3F32, TyVector3F64,
    TyVector3U32,
};
use voxrender::RenderMaterial;
use wgpu::{Buffer, BufferDescriptor, BufferUsages, BufferViewMut};

/// The most bytes of lit words that pass from the file to a page's buffer
/// at a time.
const CHUNK: usize = 4 << 20;

/// A baked file as a load reads it: what a
/// [`BakeWriter`](crate::BakeWriter) wrote. As a view's parts it gives the
/// lit words and the quads the file holds.
pub struct BakeReader {
    path: PathBuf,

    file: File,

    head: BakeHead,
}

impl BakeReader {
    /// Opens the file at `path` and reads its head, or gives `None` where
    /// no file lies. Errors if the file does not read or starts as no
    /// baked file does.
    pub fn open(path: &Path) -> Result<Option<Self>> {
        let mut file = match File::open(path) {
            Ok(file) => file,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(Error::bake(path, error)),
        };

        let mut head = BakeHead::zeroed();

        (file.read_exact(bytemuck::bytes_of_mut(&mut head)))
            .and_then(|()| check(head.magic == BakeHead::MAGIC, "it starts as no baked file"))
            .map_err(|error| Error::bake(path, error))?;

        Ok(Some(BakeReader {
            path: path.to_owned(),
            file,
            head,
        }))
    }

    /// The file's head. Past its version, it holds what this build's head
    /// does only where the version is this build's.
    pub fn head(&self) -> &BakeHead {
        &self.head
    }

    /// Errors unless the file holds as many bytes as its head counts, which
    /// a file cut short does not.
    pub fn check_whole(&self) -> Result<()> {
        (self.file.metadata())
            .and_then(|data| {
                check(
                    data.len() == self.head.bytes,
                    "its bytes are not the count its head holds",
                )
            })
            .map_err(|error| Error::bake(&self.path, error))
    }

    /// Reads the file's scene, with no light. Its objects keep no casters.
    /// Errors if the file does not read or its lists disagree.
    pub fn scene(&mut self) -> Result<TileScene> {
        let most = self.head.bytes;
        let mut file = BufReader::with_capacity(1 << 16, &self.file);

        (file.seek(SeekFrom::Start(size_of::<BakeHead>() as u64)))
            .and_then(|_| get_scene(&mut file, &self.head, most))
            .map_err(|error| Error::bake(&self.path, error))
    }
}

impl ViewParts for BakeReader {
    /// Lays the file's lit words out in a buffer a page, with the tiles'
    /// head words. The file's head says which sun's shadows they hold.
    fn lit(
        &mut self,
        Gpu { device, .. }: &Gpu,
        tiles: &TileScene,
        layout: &LitLayout,
        _: Option<TyVector3F64>,
    ) -> Result<Vec<Buffer>> {
        let runs = lit_runs(tiles, layout.tints.is_some());
        let mut chunk = vec![0; CHUNK];

        (layout.placed.iter().enumerate())
            .map(|(page, placed)| {
                let buffer = device.create_buffer(&BufferDescriptor {
                    label: Some("view lit corners"),
                    size: 4 * u64::from(layout.words(page)),
                    usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
                    mapped_at_creation: true,
                });

                {
                    let mut bytes = buffer
                        .get_mapped_range_mut(..)
                        .expect("a buffer mapped at creation gives its bytes");

                    // A placement's words follow one another in the file.
                    for &placement in placed {
                        let (first, _, glass) = runs[placement.to_usize()];
                        let records = layout.record_runs(tiles, placement);
                        let glass_place = layout.glass[placement].as_slice().first();
                        let tints = (layout.tints.into_iter()).flat_map(|tints| {
                            (records.iter())
                                .map(move |&(place, count)| (tints as usize + place, count))
                        });

                        let mut parts = (records.iter().copied())
                            .chain(glass_place.map(|&place| (place as usize, glass)))
                            .chain(tints);

                        let start = self.head.lit_start + 4 * first;

                        (self.file.seek(SeekFrom::Start(start)))
                            .and_then(|_| {
                                parts.try_for_each(|(place, count)| {
                                    pour(&mut self.file, &mut bytes, place, count, &mut chunk)
                                })
                            })
                            .map_err(|error| Error::bake(&self.path, error))?;
                    }

                    if let Some(lamps) = &layout.lamps {
                        for &(head, list) in &lamps.heads[page] {
                            let at = 4 * head as usize;

                            bytes.slice(at..at + 4).copy_from_slice(&list.to_le_bytes());
                        }
                    }
                }

                buffer.unmap();

                Ok(buffer)
            })
            .collect()
    }

    /// Reads the file's quads where it holds the ones `reach` asks for,
    /// and builds them from `tiles` otherwise.
    fn quads(
        &mut self,
        tiles: &TileScene,
        reach: Option<&dyn Fn(u32) -> f64>,
    ) -> Result<Vec<ObjectQuads>> {
        let wanted = if reach.is_some() {
            BakeHead::REACHED_QUADS
        } else {
            BakeHead::EVERY_QUAD
        };

        if self.head.quad_kind != wanted {
            return Ok(tile_quads(tiles, reach));
        }

        let most = self.head.bytes;
        let mut file = BufReader::with_capacity(1 << 16, &self.file);

        let object = |file: &mut BufReader<&File>| {
            let quads = ObjectQuads {
                positions: (get_groups::<f32>(file, most, 3)?.chunks_exact(3))
                    .map(|corner| TyVector3F32::new(corner[0], corner[1], corner[2]))
                    .collect(),
                indices: get(file, most)?,
                faces: get(file, most)?,
                materials: get(file, most)?,
            };

            check(
                quads.faces.len() == quads.materials.len()
                    && quads.indices.len() == 6 * quads.faces.len(),
                "a quad holds a face, a material, and six indices",
            )?;

            Ok(quads)
        };

        (file.seek(SeekFrom::Start(self.head.quad_start)))
            .and_then(|_| {
                (0..tiles.objects.len())
                    .map(|_| object(&mut file))
                    .collect()
            })
            .map_err(|error| Error::bake(&self.path, error))
    }
}

/// The error of a file whose lists disagree, as `what` says.
fn damaged(what: &str) -> IOError {
    IOError::new(ErrorKind::InvalidData, what)
}

/// Errors with `what` unless `held` holds.
fn check(held: bool, what: &str) -> IOResult<()> {
    if held { Ok(()) } else { Err(damaged(what)) }
}

/// Reads a list of a file of `most` bytes. A count past the file's bytes
/// errors before the list takes any room.
fn get<T: Pod>(file: &mut impl Read, most: u64) -> IOResult<Vec<T>> {
    let mut count = [0; 8];

    file.read_exact(&mut count)?;

    let count = u64::from_le_bytes(count);
    let fits = (count.checked_mul(size_of::<T>() as u64)).is_some_and(|bytes| bytes <= most);

    check(fits, "a list runs past the file's end")?;

    let mut values = vec![T::zeroed(); count as usize];

    file.read_exact(bytemuck::cast_slice_mut(&mut values))?;

    Ok(values)
}

/// Reads a list whose values come `group` at a time.
fn get_groups<T: Pod>(file: &mut impl Read, most: u64, group: usize) -> IOResult<Vec<T>> {
    let values = get(file, most)?;

    check(values.len() % group == 0, "a list holds part of a value")?;

    Ok(values)
}

/// Moves the `count` words that follow in `file` to the words from `place`
/// of `bytes`, `chunk`'s bytes at a time at the most.
fn pour(
    file: &mut impl Read,
    bytes: &mut BufferViewMut,
    place: usize,
    count: usize,
    chunk: &mut [u8],
) -> IOResult<()> {
    let (mut at, end) = (4 * place, 4 * (place + count));

    while at < end {
        let most = (end - at).min(chunk.len());
        let part = &mut chunk[..most];

        file.read_exact(part)?;
        bytes.slice(at..at + part.len()).copy_from_slice(part);
        at += part.len();
    }

    Ok(())
}

/// Reads a scene as `put_scene` wrote it, under `head`, from a file of
/// `most` bytes.
fn get_scene(file: &mut impl Read, head: &BakeHead, most: u64) -> IOResult<TileScene> {
    let mut tiles = TileScene::new(head.glass != 0, head.coarser != 0);
    let materials: Vec<f64> = get_groups(file, most, 13)?;

    // A material takes the place it held, and says again whether it
    // passes light.
    for (place, values) in materials.chunks_exact(13).enumerate() {
        let [red, green, blue, alpha] = [values[0], values[1], values[2], values[3]];

        let material = RenderMaterial {
            base_color: TyLinSrgbaF64::new(red, green, blue, alpha),
            metallic: values[4],
            roughness: values[5],
            transmission: values[6],
            ior: values[7],
            emissive_color: TyLinSrgbF64::new(values[8], values[9], values[10]),
            emissive_strength: values[11],
            occlusion_strength: values[12],
        };

        check(
            tiles.place_material(&material) as usize == place,
            "two materials are the same",
        )?;
    }

    let placed: Vec<u32> = get(file, most)?;
    let transforms: Vec<f64> = get_groups(file, most, 10)?;
    let [count] = get::<u32>(file, most)?[..] else {
        return Err(damaged("the objects' count is one number"));
    };

    check(
        transforms.len() == 10 * placed.len(),
        "each placement holds a transform",
    )?;

    for _ in 0..count {
        tiles.objects.push(get_object(file, most)?);
    }

    for (&object, values) in placed.iter().zip(transforms.chunks_exact(10)) {
        check(object < count, "a placement's object is the scene's")?;

        tiles.placements.push(TilePlacement {
            object: UsizeId::from_usize(object as usize),
            transform: TyTransformF64::new(
                TyVector3F64::new(values[0], values[1], values[2]),
                TyQuaternionF64::from_xyzw(values[3], values[4], values[5], values[6]),
                TyVector3F64::new(values[7], values[8], values[9]),
            ),
        });
    }

    Ok(tiles)
}

/// Reads one object's tiles as `put_object` wrote them.
fn get_object<R: Read>(file: &mut R, most: u64) -> IOResult<ObjectTiles> {
    let corner = |words: &[u32]| TyVector3U32::new(words[0], words[1], words[2]);
    let corners = |words: &[u32]| -> CellBox { (corner(words), corner(&words[3..])) };

    let boxes = |file: &mut R| -> IOResult<Vec<TileBox>> {
        Ok((get_groups::<u32>(file, most, 7)?.chunks_exact(7))
            .map(|words| TileBox {
                cells: corners(words),
                tile: UsizeId::<BObjectTile>::from_usize(words[6] as usize),
            })
            .collect())
    };

    let [x, y, z, span, shift_x, shift_y, shift_z] = get::<u32>(file, most)?[..] else {
        return Err(damaged("an object starts with seven numbers"));
    };

    let mask_tiles: Vec<u32> = get_groups(file, most, 5)?;
    let solids = boxes(file)?;
    let marched = boxes(file)?;
    let words: Vec<u32> = get(file, most)?;
    let recorded: Vec<u16> = get(file, most)?;
    let entries: Vec<u8> = get(file, most)?;
    let records: usize = (mask_tiles.chunks_exact(5))
        .map(|tile| tile[4] as usize)
        .sum();

    check(
        recorded.len() == records && entries.len() == records,
        "a mask tile's record cells are its count",
    )?;

    let (mut recorded, mut entries) = (recorded.as_slice(), entries.as_slice());

    let mask_tiles = (mask_tiles.chunks_exact(5))
        .map(|tile| {
            let (cells, rest) = recorded.split_at(tile[4] as usize);
            let (held, others) = entries.split_at(tile[4] as usize);

            (recorded, entries) = (rest, others);

            MaskTile {
                corner: corner(tile),
                offset: tile[3],
                recorded: cells.to_vec(),
                entries: held.to_vec(),
            }
        })
        .collect();

    let glass_tiles: Vec<u32> = get_groups(file, most, 8)?;
    let glass_boxes = boxes(file)?;
    let glass_words: Vec<u32> = get(file, most)?;
    let glass_cells: Vec<u16> = get(file, most)?;
    let surfaces: usize = (glass_tiles.chunks_exact(8))
        .map(|tile| tile[7] as usize)
        .sum();

    check(
        glass_cells.len() == surfaces,
        "a glass tile's cells are its count",
    )?;

    let mut glass_cells = glass_cells.as_slice();

    let glass_tiles = (glass_tiles.chunks_exact(8))
        .map(|tile| {
            let (cells, rest) = glass_cells.split_at(tile[7] as usize);

            glass_cells = rest;

            GlassTile {
                surfaces: corners(tile),
                offset: tile[6],
                cells: cells.to_vec(),
            }
        })
        .collect();

    let slabs = (get_groups::<u32>(file, most, 6)?.chunks_exact(6))
        .map(corners)
        .collect();

    Ok(ObjectTiles::of(
        TyVector3U32::new(x, y, z),
        TileMasks {
            tiles: IdVec::from_vec(mask_tiles),
            solids,
            boxes: marched,
            words,
        },
        GlassTiles {
            tiles: IdVec::from_vec(glass_tiles),
            boxes: glass_boxes,
            words: glass_words,
        },
        slabs,
        span,
        TyVector3U32::new(shift_x, shift_y, shift_z),
        None,
    ))
}

#[cfg(test)]
mod tests {
    use crate::{
        BakeHead, BakeReader, BakeWriter, CellGrid, TILE, TileScene, fixtures::bench_scenes,
    };
    use bytemuck::Zeroable;
    use std::{
        env,
        fs::{self, OpenOptions},
        path::PathBuf,
        process,
    };
    use ty_math::{TyTransformF64, TyVector3U32};
    use voxrender::RenderMaterial;

    /// A path for a test's file, which no other test or process takes.
    fn path(name: &str) -> PathBuf {
        env::temp_dir().join(format!("voxrender-bench-{}-{name}.bake", process::id()))
    }

    fn head() -> BakeHead {
        BakeHead {
            magic: BakeHead::MAGIC,
            version: BakeHead::VERSION,
            glass: 1,
            coarser: 1,
            ..BakeHead::zeroed()
        }
    }

    #[test]
    fn a_scene_reads_back_as_it_was_written() {
        // A floor three tiles wide, which keeps coarser copies.
        let mut floor = TileScene::new(true, true);
        let stone = floor.place_material(&RenderMaterial::default());

        let grid = CellGrid {
            bounds: TyVector3U32::new(40, 2, 40),
            cells: (0..40 * 2 * 40)
                .map(|cell| if cell / 40 % 2 == 0 { stone + 1 } else { 0 })
                .collect(),
        };

        let object = floor.push_object(&grid, [0; 3]).unwrap();

        floor.place_object(object, TyTransformF64::IDENTITY);

        // The golden scenes, which build in little time.
        let scenes = (bench_scenes().into_iter().take(7))
            .map(|(name, scene)| (name, TileScene::of(&scene, true, true).unwrap()))
            .chain([("floor", floor)]);

        // Whether a scene so far kept a coarser copy, glass, and a slab.
        let mut kept = [false; 3];

        for (index, (name, tiles)) in scenes.enumerate() {
            let path = path(&format!("scene-{index}"));
            let bytes = (BakeWriter::new(&path, head(), &tiles).unwrap())
                .finish()
                .unwrap();

            let mut reader = BakeReader::open(&path).unwrap().unwrap();

            reader.check_whole().unwrap();

            let read = reader.scene().unwrap();

            assert_eq!(reader.head().bytes, bytes, "{name}");
            fs::remove_file(&path).unwrap();

            assert_eq!(read.materials, tiles.materials, "{name}");
            assert_eq!(read.opaque, tiles.opaque, "{name}");
            assert_eq!(read.glass_materials, tiles.glass_materials, "{name}");
            assert_eq!((read.glass, read.coarser), (true, true), "{name}");
            assert_eq!(read.placements.len(), tiles.placements.len(), "{name}");
            assert_eq!(read.objects.len(), tiles.objects.len(), "{name}");

            for (read, placed) in read.placements.iter().zip(&tiles.placements) {
                assert_eq!(read.object, placed.object, "{name}");
                assert_eq!(read.transform, placed.transform, "{name}");
            }

            for (read, object) in read.objects.iter().zip(&tiles.objects) {
                kept[0] |= object.span > 1;
                kept[1] |= !object.glass.tiles.is_empty();
                kept[2] |= !object.slabs.is_empty();

                assert_eq!(read.bounds, object.bounds, "{name}");
                assert_eq!((read.span, read.shift), (object.span, object.shift));
                assert_eq!(read.slabs, object.slabs, "{name}");
                assert!(read.casters.is_none(), "{name}");

                assert_eq!(read.masks.words, object.masks.words, "{name}");
                assert_eq!(read.masks.solids, object.masks.solids, "{name}");
                assert_eq!(read.masks.boxes, object.masks.boxes, "{name}");
                assert_eq!(read.masks.tiles.len(), object.masks.tiles.len());

                for (read, tile) in read.masks.tiles.iter().zip(&object.masks.tiles) {
                    assert_eq!((read.corner, read.offset), (tile.corner, tile.offset));
                    assert_eq!(read.recorded, tile.recorded, "{name}");
                    assert_eq!(read.entries, tile.entries, "{name}");
                }

                assert_eq!(read.glass.words, object.glass.words, "{name}");
                assert_eq!(read.glass.boxes, object.glass.boxes, "{name}");
                assert_eq!(read.glass.tiles.len(), object.glass.tiles.len());

                for (read, tile) in read.glass.tiles.iter().zip(&object.glass.tiles) {
                    assert_eq!((read.surfaces, read.offset), (tile.surfaces, tile.offset));
                    assert_eq!(read.cells, tile.cells, "{name}");
                }

                // Each tile of the grid leads to the tiles it led to.
                let counts = object.counts();

                for x in 0..counts.x {
                    for y in 0..counts.y {
                        for z in 0..counts.z {
                            let tile = TyVector3U32::new(x, y, z);

                            assert_eq!(read.tile_at(tile), object.tile_at(tile), "{name}");
                            assert_eq!(read.glass_at(tile), object.glass_at(tile), "{name}");
                        }
                    }
                }

                assert!(counts.max_element() * TILE >= object.bounds.max_element());
            }
        }

        assert_eq!(kept, [true; 3]);
    }

    #[test]
    fn a_file_cut_short_does_not_pass_for_whole() {
        let (_, scene) = bench_scenes().swap_remove(0);
        let tiles = TileScene::of(&scene, true, true).unwrap();
        let path = path("short");
        let bytes = (BakeWriter::new(&path, head(), &tiles).unwrap())
            .finish()
            .unwrap();

        (OpenOptions::new().write(true).open(&path).unwrap())
            .set_len(bytes - 1)
            .unwrap();

        let reader = BakeReader::open(&path).unwrap().unwrap();
        let cut = reader.check_whole();

        fs::remove_file(&path).unwrap();

        assert!(cut.is_err());
    }

    #[test]
    fn a_path_with_no_file_gives_no_reader() {
        assert!(BakeReader::open(&path("none")).unwrap().is_none());
    }

    #[test]
    fn a_file_that_starts_as_no_baked_file_does_not_open() {
        let path = path("other");

        fs::write(&path, [7; 200]).unwrap();

        let opened = BakeReader::open(&path);

        fs::remove_file(&path).unwrap();

        assert!(opened.is_err());
    }
}
