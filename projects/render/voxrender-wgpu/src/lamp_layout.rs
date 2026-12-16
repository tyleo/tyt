use crate::{
    BObjectTile, BTilePlacement, Error, Gpu, LampBake, LampBakeTile, LampFill, LampTile, LitLayout,
    Result, SavedPipelines, TILE, TileMasks, TilePlacement, TileScene, ViewLamp, to_word,
    world_box,
};
use branded_id::{IdRange, IteratorExt, UsizeId};
use ty_math::{TyVector3F64, TyVector3U32};
use wgpu::Buffer;

/// The words before a page's lamps' terms.
const HEAD: u32 = 2;

/// The words of a tile's list before its lamps' entries.
const LIST_HEAD: usize = 2;

/// A tile some lamp reaches: its first lit word, the lamps' places, its
/// placement, and the tile among its object's tiles.
type Reached = (
    u32,
    Vec<usize>,
    UsizeId<BTilePlacement>,
    UsizeId<BObjectTile>,
);

/// Where a view's point and spot lights' words lie in each page's lit
/// words, past the sun's. A page's lamp words hold, in order:
///
/// 1. the bits of the count of the table's slots, then the table's first
///    word
/// 2. each lamp's terms, as `box_view.wgsl`'s `lamps_light` reads them
/// 3. the table, two words a slot: the first lit word of a tile some lamp
///    reaches plus one, or zero for an empty slot, then the first word of
///    the tile's list
/// 4. each such tile's list: the first of its baked words, or
///    [`NO_BAKE`](Self::NO_BAKE) for a tile no baked lamp reaches, then the
///    count of its lamps that shade per pixel, then for each its place
///    among the lamps and the first word of its corners for the tile, or
///    [`NO_CORNERS`](Self::NO_CORNERS) for a lamp that casts no shadow
/// 5. the corners, a word for each record cell of a tile, as the sun's lie
/// 6. the baked words of each tile some baked lamp reaches: a word for each
///    record cell, then four for each face its lamps can light, a word a
///    corner, in the order of the cells and their faces. A cell's word holds
///    a bit for each such face, as [`TileMasks`] numbers the faces, under
///    the offset of its first face's words from the tile's first word. A
///    corner's word holds its light as `lamp_bake.wgsl` packs it
/// 7. [`TileMasks::SPARE`] spare words
pub struct LampLayout {
    /// The first of the lamps' words in every page.
    pub start: u32,

    /// Each page's lamp words, with the corners zero for the fill.
    pub words: Vec<Vec<u32>>,

    /// Each page's tiles under a lamp that casts shadows.
    pub fills: Vec<Vec<LampTile>>,

    /// Each page's tiles under a baked lamp.
    pub bakes: Vec<Vec<LampBakeTile>>,
}

impl LampLayout {
    /// `box_view.wgsl`'s `NO_CORNERS`.
    pub const NO_CORNERS: u32 = u32::MAX;

    /// `box_view.wgsl`'s `NO_BAKE`.
    pub const NO_BAKE: u32 = u32::MAX;

    /// Lays out the words of `lamps` past those of `layout`, which lays out
    /// `tiles`' lit words. A tile takes the lamps whose light can reach it,
    /// in the order of `lamps`. Each lamp holds its index among the scene's
    /// lights. Errors if a tile takes more than `most` lamps that shade per
    /// pixel, or a lamp reaches a material that passes light.
    pub fn new(
        tiles: &TileScene,
        layout: &LitLayout,
        lamps: &[(usize, ViewLamp)],
        most: usize,
    ) -> Result<Self> {
        let placed = |placement| {
            let TilePlacement { object, transform } = &tiles.placements[placement];

            (transform, &tiles.objects[*object])
        };

        for &(light, lamp) in lamps {
            for placement in IdRange::from_len(tiles.placements.len()) {
                let (transform, object) = placed(placement);

                let glassy = (object.glass.boxes.iter()).any(|drawn| {
                    let (low, high) = world_box(transform, drawn.cells.0, drawn.cells.1);

                    lamp.reaches(low, high)
                });

                if glassy {
                    return Err(Error::LitGlass { light });
                }
            }
        }

        let start = (0..layout.cells.len())
            .map(|page| layout.cell_words(page))
            .max()
            .expect("a view has a page");

        let terms = lamps.iter().flat_map(|(_, lamp)| {
            let (scale, offset) = lamp.cone_terms();
            let (axis, _, _) = lamp.cone.unwrap_or_default();
            let light = lamp.light;

            [
                lamp.position.x,
                lamp.position.y,
                lamp.position.z,
                lamp.range.map_or(0.0, |range| 1.0 / range),
                light.red,
                light.green,
                light.blue,
                scale,
                axis.x,
                axis.y,
                axis.z,
                offset,
            ]
            .map(|term| (term as f32).to_bits())
        });

        let terms: Vec<u32> = terms.collect();
        let mut words = Vec::new();
        let mut fills = Vec::new();
        let mut bakes = Vec::new();

        for placed_here in &layout.placed {
            let mut reached: Vec<Reached> = Vec::new();

            for &placement in placed_here {
                let (transform, object) = placed(placement);
                let masks = &object.masks;

                for (index, tile) in masks.tiles.iter().enumerate_ids() {
                    if tile.recorded.is_empty() {
                        continue;
                    }

                    let high = (tile.corner + TILE).min(object.bounds);
                    let (low, high) = world_box(transform, tile.corner, high);

                    let on: Vec<usize> = (lamps.iter().enumerate())
                        .filter(|(_, (_, lamp))| lamp.reaches(low, high))
                        .map(|(at, _)| at)
                        .collect();

                    let shaded = on.iter().filter(|&&lamp| !lamps[lamp].1.baked).count();

                    if shaded > most {
                        return Err(Error::CrowdedTile {
                            lights: shaded,
                            most,
                            low,
                            high,
                        });
                    }

                    if !on.is_empty() {
                        let before = masks.words[(tile.offset + TileMasks::FIRST) as usize];

                        reached.push((layout.places[placement] + before, on, placement, index));
                    }
                }
            }

            let slots = (reached.len() * 2).next_power_of_two().max(2);
            let bits = slots.trailing_zeros();
            let table = start + HEAD + to_word(terms.len());
            let lists = table + to_word(2 * slots);

            let listed: usize = (reached.iter())
                .map(|(_, on, _, _)| {
                    LIST_HEAD + 2 * on.iter().filter(|&&lamp| !lamps[lamp].1.baked).count()
                })
                .sum();

            let mut corners = lists + to_word(listed);

            let mut page = vec![bits, table];
            let mut slot_words = vec![0; 2 * slots];
            let mut list_words = Vec::with_capacity(listed);
            let mut page_fills = Vec::new();
            let mut page_bakes = Vec::new();

            page.extend(&terms);

            for (first, on, placement, tile) in reached {
                let mut slot = first.wrapping_mul(0x9e37_79b1) >> (32 - bits);

                while slot_words[2 * slot as usize] != 0 {
                    slot = (slot + 1) & (to_word(slots) - 1);
                }

                let list = list_words.len();

                slot_words[2 * slot as usize] = first + 1;
                slot_words[2 * slot as usize + 1] = lists + to_word(list);

                let (_, object) = placed(placement);
                let cells = to_word(object.masks.tiles[tile].recorded.len());
                let mut shaded = Vec::new();
                let mut baked_lamps = Vec::new();

                for lamp in on {
                    let ViewLamp { shadow, baked, .. } = lamps[lamp].1;
                    let mut lamp_corners = Self::NO_CORNERS;

                    if shadow {
                        page_fills.push(LampTile {
                            lamp,
                            placement,
                            tile,
                            first: corners,
                        });

                        lamp_corners = corners;
                        corners += cells;
                    }

                    if baked {
                        baked_lamps.push((lamp, lamp_corners));
                    } else {
                        shaded.extend([to_word(lamp), lamp_corners]);
                    }
                }

                list_words.extend([Self::NO_BAKE, to_word(shaded.len() / 2)]);
                list_words.extend(shaded);

                if !baked_lamps.is_empty() {
                    let bake = LampBakeTile {
                        placement,
                        tile,
                        first: 0,
                        lamps: baked_lamps,
                    };

                    page_bakes.push((list, bake));
                }
            }

            // The baked words follow the corners.
            let mut next = corners;
            let mut baked_words = Vec::new();

            for (list, bake) in &mut page_bakes {
                let faces = lit_faces(tiles, bake, lamps);
                let mut offset = to_word(faces.len());

                bake.first = next;
                list_words[*list] = next;

                for &face_bits in &faces {
                    baked_words.push(offset << 6 | u32::from(face_bits));
                    offset += 4 * face_bits.count_ones();
                }

                baked_words.resize(baked_words.len() + (offset as usize - faces.len()), 0);
                next += offset;
            }

            page.extend(slot_words);
            page.extend(list_words);
            page.resize((corners - start) as usize, 0);
            page.extend(baked_words);
            page.resize((next + TileMasks::SPARE - start) as usize, 0);

            words.push(page);
            bakes.push(page_bakes.into_iter().map(|(_, bake)| bake).collect());
            fills.push(page_fills);
        }

        Ok(LampLayout {
            start,
            words,
            fills,
            bakes,
        })
    }

    /// Writes each page's lamp words in its buffer of `lit`, which lays out
    /// `tiles`' words, fills the corners of `lamps` that cast shadows, and
    /// bakes the baked lamps' light. Errors if a lamp lies out of a
    /// placement's grid range, or if a dispatch's submit or its wait fails.
    pub fn write(
        &self,
        gpu: &Gpu,
        tiles: &TileScene,
        lamps: &[(usize, ViewLamp)],
        lit: &[Buffer],
    ) -> Result<()> {
        for (words, buffer) in self.words.iter().zip(lit) {
            gpu.queue.ungated().write_buffer(
                buffer,
                u64::from(self.start) * 4,
                bytemuck::cast_slice(words),
            );
        }

        let cache = gpu.pipelines.as_ref().map(SavedPipelines::cache);

        if !self.fills.iter().all(Vec::is_empty) {
            let fill = LampFill::new(&gpu.device, cache, tiles, lamps)?;

            for (fills, buffer) in self.fills.iter().zip(lit) {
                fill.fill(gpu, tiles, fills, buffer)?;
            }
        }

        if !self.bakes.iter().all(Vec::is_empty) {
            let bake = LampBake::new(&gpu.device, cache);

            for (bakes, buffer) in self.bakes.iter().zip(lit) {
                bake.bake(gpu, tiles, bakes, buffer, self.start + HEAD)?;
            }
        }

        Ok(())
    }
}

/// The faces of each record cell of `bake`'s tile that its lamps can
/// light, a bit a face: each face onto a cell that is not opaque, with some
/// lamp in front of it and in reach.
fn lit_faces(tiles: &TileScene, bake: &LampBakeTile, lamps: &[(usize, ViewLamp)]) -> Vec<u8> {
    let TilePlacement { object, transform } = &tiles.placements[bake.placement];
    let object = &tiles.objects[*object];
    let tile = &object.masks.tiles[bake.tile];

    // The tile's low corner in the world and a cell's step along each axis.
    let corner = tile.corner.as_dvec3();
    let origin = transform.transform_point(corner);

    let axes = [TyVector3F64::X, TyVector3F64::Y, TyVector3F64::Z]
        .map(|axis| transform.transform_point(corner + axis) - origin);

    // Each lamp's position from the tile's corner, and its range.
    let lit_by: Vec<_> = (bake.lamps.iter())
        .map(|&(lamp, _)| {
            let ViewLamp {
                position, range, ..
            } = lamps[lamp].1;

            (position - origin, range)
        })
        .collect();

    let faces_of = |index: u16| {
        let index = u32::from(index);
        let within = TyVector3U32::new(index >> 4 & 15, index >> 8, index & 15);
        let cell = (tile.corner + within).to_array().map(i64::from);

        (0..6).fold(0, |bits, face| {
            let (axis, up) = (face / 2, face % 2 == 1);
            let mut beside = cell;

            beside[axis] += if up { 1 } else { -1 };

            if object.opaque_at(beside).is_some() {
                return bits;
            }

            // The face's center and its normal's direction.
            let mut center = within.as_dvec3() + TyVector3F64::splat(0.5);

            center[axis] += if up { 0.5 } else { -0.5 };

            let point = axes[0] * center.x + axes[1] * center.y + axes[2] * center.z;
            let normal = if up { axes[axis] } else { -axes[axis] };

            // Half the face's diagonal.
            let half = (axes[(axis + 1) % 3] + axes[(axis + 2) % 3]).length() * 0.5;

            let lit = lit_by.iter().any(|&(position, range)| {
                let near = range.is_none_or(|range| (position - point).length() - half < range);

                near && (position - point).dot(normal) > 0.0
            });

            if lit { bits | 1 << face } else { bits }
        })
    };

    tile.recorded.iter().map(|&index| faces_of(index)).collect()
}

#[cfg(test)]
mod tests {
    use crate::{
        BObjectTile, BTilePlacement, Error, LampLayout, LitLayout, TileMasks, TileScene,
        ViewLights, ViewPages,
    };
    use branded_id::UsizeId;
    use voxrender::{RenderShadow, fixtures::room_scene};

    /// The tiles of the room under its point light, their lit words'
    /// layout, and their lights.
    fn room() -> (TileScene, LitLayout, ViewLights) {
        let tiles = TileScene::of(&room_scene(RenderShadow::PerCorner), false, false).unwrap();
        let pages = ViewPages::new(&tiles, [], 1 << 30, false).unwrap();
        let layout = LitLayout::new(&tiles, &pages, false);
        let lights = ViewLights::new(&tiles.lights).unwrap();

        (tiles, layout, lights)
    }

    #[test]
    fn a_tile_finds_its_list_by_its_first_word() {
        let (tiles, layout, lights) = room();
        let lamps = LampLayout::new(&tiles, &layout, &lights.lamps, 8).unwrap();
        let word = |at: u32| lamps.words[0][(at - lamps.start) as usize];
        let (bits, table) = (word(lamps.start), word(lamps.start + 1));

        assert!(!lamps.fills[0].is_empty());

        for fill in &lamps.fills[0] {
            let object = &tiles.objects[tiles.placements[fill.placement].object];
            let tile = &object.masks.tiles[fill.tile];
            let before = object.masks.words[(tile.offset + TileMasks::FIRST) as usize];
            let first = layout.places[fill.placement] + before;

            // The probe `box_view.wgsl`'s `lamp_list` makes.
            let mut slot = first.wrapping_mul(0x9e37_79b1) >> (32 - bits);

            while word(table + 2 * slot) != first + 1 {
                assert_ne!(word(table + 2 * slot), 0, "the table holds the tile");

                slot = (slot + 1) & ((1 << bits) - 1);
            }

            let list = word(table + 2 * slot + 1);

            assert_eq!([word(list), word(list + 1)], [LampLayout::NO_BAKE, 1]);
            assert_eq!([word(list + 2), word(list + 3)], [0, fill.first]);
        }
    }

    #[test]
    fn a_baked_lamp_lists_its_tiles_baked_words_and_crowds_no_tile() {
        let (tiles, layout, mut lights) = room();

        lights.lamps[0].1.baked = true;

        let lamps = LampLayout::new(&tiles, &layout, &lights.lamps, 0).unwrap();
        let word = |at: u32| lamps.words[0][(at - lamps.start) as usize];
        let (fills, bakes) = (&lamps.fills[0], &lamps.bakes[0]);

        let cells = |placement: UsizeId<BTilePlacement>, tile: UsizeId<BObjectTile>| {
            let object = &tiles.objects[tiles.placements[placement].object];

            object.masks.tiles[tile].recorded.len() as u32
        };

        // The lists follow the table, two words each, and the baked words
        // follow the last tile's corners.
        let lists = word(lamps.start + 1) + 2 * (1 << word(lamps.start));
        let last = fills.last().unwrap();
        let mut next = last.first + cells(last.placement, last.tile);
        let mut faces = 0;

        assert_eq!(fills.len(), bakes.len());

        for (at, (fill, bake)) in (0..).zip(fills.iter().zip(bakes)) {
            let list = lists + 2 * at;
            let cells = cells(bake.placement, bake.tile);

            assert_eq!(bake.lamps, [(0, fill.first)]);
            assert_eq!([word(list), word(list + 1)], [bake.first, 0]);
            assert_eq!(bake.first, next);

            // Each cell's faces follow the cells' words and the faces before.
            let mut offset = cells;

            for cell in 0..cells {
                let index = word(bake.first + cell);

                assert_eq!(index >> 6, offset);

                offset += 4 * (index & 63).count_ones();
            }

            faces += (offset - cells) / 4;
            next += offset;
        }

        assert!(faces > 0, "the lamp lights some faces");
    }

    #[test]
    fn a_tile_past_its_most_lights_errors() {
        let (tiles, layout, lights) = room();

        assert!(matches!(
            LampLayout::new(&tiles, &layout, &lights.lamps, 0),
            Err(Error::CrowdedTile {
                lights: 1,
                most: 0,
                ..
            })
        ));
    }
}
