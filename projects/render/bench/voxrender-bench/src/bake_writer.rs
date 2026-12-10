use crate::{
    BakeHead, CellBox, Error, GatedQueue, LitLayout, ObjectQuads, ObjectTiles, Result, TileBox,
    TileScene, ViewParts, lit_buffers, lit_runs, map_readback, tile_quads, to_word,
};
use bytemuck::Pod;
use std::{
    ffi::OsString,
    fs::{self, File},
    io::{BufWriter, Error as IOError, Result as IOResult, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};
use ty_math::TyVector3F64;
use voxrender::RenderMaterial;
use wgpu::{Buffer, BufferDescriptor, BufferUsages, CommandEncoderDescriptor, Device};

/// A baked file as it fills. The file takes a scene first, and then the
/// parts of the scene's view as the view asks for them. Every number is
/// little-endian. A list is a count in 8 bytes and then its values.
///
/// The file holds:
///
/// 1. A [`BakeHead`]
/// 2. The scene's materials as a list of 13 `f64`s each, in the order of
///    [`RenderMaterial`]'s fields
/// 3. Each placement's object as a list of `u32`s, then each placement's
///    transform as a list of 10 `f64`s: its position, its rotation from x
///    to w, and its scale
/// 4. The count of the scene's objects as a list of one `u32`, then each
///    object as `put_object` writes it
/// 5. From the head's `lit_start`, each placement's lit words as
///    [`lit_runs`] lays them out, with no count
/// 6. From the head's `quad_start`, each object's quads as four lists: the
///    corners as three `f32`s each, the indices, the faces, and the
///    materials. A file whose view traced no ray holds none
///
/// The file fills beside its path and takes its name once it ends, so a
/// path never holds part of a file.
pub struct BakeWriter {
    /// Where the file lands.
    path: PathBuf,

    /// Where the file fills.
    partial: PathBuf,

    file: BufWriter<File>,

    head: BakeHead,
}

impl BakeWriter {
    /// Starts the file that lands at `path` with `tiles`, under a `head`
    /// that says what the scene came from. The writer fills in where the
    /// file's parts lie. Errors if the file does not write.
    pub fn new(path: &Path, head: BakeHead, tiles: &TileScene) -> Result<Self> {
        let mut partial = OsString::from(path);

        partial.push(".part");

        let partial = PathBuf::from(partial);

        let start = || {
            let mut file = BufWriter::with_capacity(1 << 20, File::create(&partial)?);

            file.write_all(bytemuck::bytes_of(&head))?;
            put_scene(&mut file, tiles)?;

            Ok(file)
        };

        let file = start().map_err(|error| failed(path, error))?;

        Ok(BakeWriter {
            path: path.to_owned(),
            partial,
            file,
            head,
        })
    }

    /// Ends the file, which then takes its name. Returns the file's bytes.
    /// Errors if the file does not write.
    pub fn finish(mut self) -> Result<u64> {
        let mut end = || {
            let bytes = self.file.stream_position()?;

            self.head.bytes = bytes;
            self.file.seek(SeekFrom::Start(0))?;
            self.file.write_all(bytemuck::bytes_of(&self.head))?;
            self.file.flush()?;
            self.file.get_ref().sync_all()?;
            fs::rename(&self.partial, &self.path)?;

            Ok(bytes)
        };

        end().map_err(|error| failed(&self.path, error))
    }
}

impl Drop for BakeWriter {
    fn drop(&mut self) {
        // A file that ended has left this path, and one that failed
        // leaves nothing behind.
        let _ = fs::remove_file(&self.partial);
    }
}

impl ViewParts for BakeWriter {
    /// Fills the lit words as [`lit_buffers`] does and writes them. Errors
    /// with no sun, because a baked file holds a sun's shadows.
    fn lit(
        &mut self,
        device: &Device,
        queue: &GatedQueue,
        tiles: &TileScene,
        layout: &LitLayout,
        toward: Option<TyVector3F64>,
    ) -> Result<Vec<Buffer>> {
        if toward.is_none() {
            return Err(Error::NoSun);
        }

        let lit = lit_buffers(device, queue, tiles, layout, toward)?;
        let runs = lit_runs(tiles, layout.tints.is_some());
        let path = self.path.clone();
        let fail = |error| failed(&path, error);
        let start = self.file.stream_position().map_err(fail)?;

        self.head.lit_start = start;

        for (page, placed) in lit.iter().zip(&layout.placed) {
            let readback = device.create_buffer(&BufferDescriptor {
                label: Some("bake readback"),
                size: page.size(),
                usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });

            let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor {
                label: Some("bake readback"),
            });

            encoder.copy_buffer_to_buffer(page, 0, &readback, 0, None);
            queue.submit([encoder.finish()]);
            map_readback(device, &readback)?;

            let words = readback.get_mapped_range(..).map_err(Error::MapRange)?;

            // A page's placements lie in another order than the file's.
            for &placement in placed {
                let (first, records, glass) = runs[placement.to_usize()];
                let place = layout.places[placement] as usize;
                let glass_place = layout.glass[placement].as_slice().first();
                let tints = (layout.tints).map(|tints| ((tints as usize + place), records));

                let parts = [
                    Some((place, records)),
                    glass_place.map(|&place| (place as usize, glass)),
                    tints,
                ];

                (self.file.seek(SeekFrom::Start(start + 4 * first))).map_err(fail)?;

                for (place, count) in parts.into_iter().flatten() {
                    (self.file.write_all(&words[4 * place..4 * (place + count)])).map_err(fail)?;
                }
            }
        }

        self.file.seek(SeekFrom::End(0)).map_err(fail)?;

        Ok(lit)
    }

    /// Builds the quads as [`tile_quads`] does and writes them.
    fn quads(
        &mut self,
        tiles: &TileScene,
        reach: Option<&dyn Fn(u32) -> f64>,
    ) -> Result<Vec<ObjectQuads>> {
        let quads = tile_quads(tiles, reach);

        let mut write = || {
            self.head.quad_start = self.file.stream_position()?;

            self.head.quad_kind = if reach.is_some() {
                BakeHead::REACHED_QUADS
            } else {
                BakeHead::EVERY_QUAD
            };

            for object in &quads {
                let corners: Vec<f32> = (object.positions.iter())
                    .flat_map(|corner| corner.to_array())
                    .collect();

                put(&mut self.file, &corners)?;
                put(&mut self.file, &object.indices)?;
                put(&mut self.file, &object.faces)?;
                put(&mut self.file, &object.materials)?;
            }

            Ok(())
        };

        write().map_err(|error| failed(&self.path, error))?;

        Ok(quads)
    }
}

/// The error of a baked file at `path` that did not write.
fn failed(path: &Path, error: IOError) -> Error {
    Error::Bake {
        path: path.to_owned(),
        error: error.to_string(),
    }
}

/// Writes `values` as a list.
fn put<T: Pod>(file: &mut impl Write, values: &[T]) -> IOResult<()> {
    file.write_all(&(values.len() as u64).to_le_bytes())?;
    file.write_all(bytemuck::cast_slice(values))
}

/// Writes `tiles`' materials, placements, and objects.
fn put_scene(file: &mut impl Write, tiles: &TileScene) -> IOResult<()> {
    let materials: Vec<f64> = (tiles.materials.iter())
        .flat_map(|material| {
            let RenderMaterial {
                base_color,
                metallic,
                roughness,
                transmission,
                ior,
                emissive_color,
                emissive_strength,
                occlusion_strength,
            } = *material;

            [
                base_color.red,
                base_color.green,
                base_color.blue,
                base_color.alpha,
                metallic,
                roughness,
                transmission,
                ior,
                emissive_color.red,
                emissive_color.green,
                emissive_color.blue,
                emissive_strength,
                occlusion_strength,
            ]
        })
        .collect();

    let placed: Vec<u32> = (tiles.placements.iter())
        .map(|placement| to_word(placement.object.to_usize()))
        .collect();

    let transforms: Vec<f64> = (tiles.placements.iter())
        .flat_map(|placement| {
            let transform = &placement.transform;
            let [x, y, z] = transform.position.to_array();
            let [i, j, k, w] = transform.rotation.to_array();
            let [scale_x, scale_y, scale_z] = transform.scale.to_array();

            [x, y, z, i, j, k, w, scale_x, scale_y, scale_z]
        })
        .collect();

    put(file, &materials)?;
    put(file, &placed)?;
    put(file, &transforms)?;
    put(file, &[to_word(tiles.objects.len())])?;

    for object in &tiles.objects {
        put_object(file, object)?;
    }

    Ok(())
}

/// Writes one object's tiles as 14 lists:
///
/// 1. Seven `u32`s: the grid's bounds, the object's span, and its shift
/// 2. Five `u32`s for each mask tile: its corner, its offset, and how many
///    record cells it holds
/// 3. The solid boxes, then the marched ones, each box as `box_words`
///    gives it
/// 4. The mask tiles' words
/// 5. Every mask tile's record cells in the tiles' order as `u16`s, then
///    each record cell's entry as a `u8`
/// 6. Eight `u32`s for each glass tile: the low and high corners of its
///    surfaces, its offset, and how many cells with a surface it holds
/// 7. The glass tiles' boxes, then their words
/// 8. Every glass tile's cells with a surface in the tiles' order as
///    `u16`s
/// 9. Six `u32`s for each slab: its low and high corners
fn put_object(file: &mut impl Write, object: &ObjectTiles) -> IOResult<()> {
    let ObjectTiles {
        bounds,
        masks,
        glass,
        slabs,
        span,
        shift,
        ..
    } = object;

    let corners = |(low, high): CellBox| [low.x, low.y, low.z, high.x, high.y, high.z];
    let [x, y, z] = bounds.to_array();
    let [shift_x, shift_y, shift_z] = shift.to_array();

    let mask_tiles: Vec<u32> = (masks.tiles.iter())
        .flat_map(|tile| {
            let [x, y, z] = tile.corner.to_array();

            [x, y, z, tile.offset, to_word(tile.recorded.len())]
        })
        .collect();

    let recorded: Vec<u16> = (masks.tiles.iter())
        .flat_map(|tile| &tile.recorded)
        .copied()
        .collect();

    let entries: Vec<u8> = (masks.tiles.iter())
        .flat_map(|tile| &tile.entries)
        .copied()
        .collect();

    let glass_tiles: Vec<u32> = (glass.tiles.iter())
        .flat_map(|tile| {
            let [low_x, low_y, low_z, high_x, high_y, high_z] = corners(tile.surfaces);
            let cells = to_word(tile.cells.len());

            [
                low_x,
                low_y,
                low_z,
                high_x,
                high_y,
                high_z,
                tile.offset,
                cells,
            ]
        })
        .collect();

    let glass_cells: Vec<u16> = (glass.tiles.iter())
        .flat_map(|tile| &tile.cells)
        .copied()
        .collect();

    let slabs: Vec<u32> = slabs.iter().flat_map(|&slab| corners(slab)).collect();

    put(file, &[x, y, z, *span, shift_x, shift_y, shift_z])?;
    put(file, &mask_tiles)?;
    put(file, &box_words(&masks.solids))?;
    put(file, &box_words(&masks.boxes))?;
    put(file, &masks.words)?;
    put(file, &recorded)?;
    put(file, &entries)?;
    put(file, &glass_tiles)?;
    put(file, &box_words(&glass.boxes))?;
    put(file, &glass.words)?;
    put(file, &glass_cells)?;
    put(file, &slabs)
}

/// Seven `u32`s for each of `boxes`: its low and high corners and its
/// tile.
fn box_words(boxes: &[TileBox]) -> Vec<u32> {
    (boxes.iter())
        .flat_map(|drawn| {
            let (low, high) = drawn.cells;
            let tile = to_word(drawn.tile.to_usize());

            [low.x, low.y, low.z, high.x, high.y, high.z, tile]
        })
        .collect()
}
