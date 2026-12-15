use crate::{
    BObjectTile, BTilePlacement, Error, Gpu, LampFill, LampTile, LitLayout, Result, SavedPipelines,
    TILE, TileMasks, TilePlacement, TileScene, ViewLamp, to_word, world_box,
};
use branded_id::{IdRange, IteratorExt, UsizeId};
use wgpu::Buffer;

/// The words before a page's lamps' terms.
const HEAD: u32 = 2;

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
/// 4. each such tile's list: the count of its lamps, then for each its place
///    among the lamps and the first word of its corners for the tile, or
///    [`NO_CORNERS`](Self::NO_CORNERS) for a lamp that casts no shadow
/// 5. the corners, a word for each record cell of a tile, as the sun's lie
/// 6. [`TileMasks::SPARE`] spare words
pub struct LampLayout {
    /// The first of the lamps' words in every page.
    pub start: u32,

    /// Each page's lamp words, with the corners zero for the fill.
    pub words: Vec<Vec<u32>>,

    /// Each page's tiles under a lamp that casts shadows.
    pub fills: Vec<Vec<LampTile>>,
}

impl LampLayout {
    /// `box_view.wgsl`'s `NO_CORNERS`.
    pub const NO_CORNERS: u32 = u32::MAX;

    /// Lays out the words of `lamps` past those of `layout`, which lays out
    /// `tiles`' lit words. A tile takes the lamps whose light can reach it,
    /// in the order of `lamps`. Each lamp holds its index among the scene's
    /// lights. Errors if a tile takes more than `most` lamps, or a lamp
    /// reaches a material that passes light.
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

                    if on.len() > most {
                        return Err(Error::CrowdedTile {
                            lights: on.len(),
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

            let listed: usize = reached.iter().map(|(_, on, _, _)| 1 + 2 * on.len()).sum();
            let mut corners = lists + to_word(listed);

            let mut page = vec![bits, table];
            let mut slot_words = vec![0; 2 * slots];
            let mut list_words = Vec::with_capacity(listed);
            let mut page_fills = Vec::new();

            page.extend(&terms);

            for (first, on, placement, tile) in reached {
                let mut slot = first.wrapping_mul(0x9e37_79b1) >> (32 - bits);

                while slot_words[2 * slot as usize] != 0 {
                    slot = (slot + 1) & (to_word(slots) - 1);
                }

                slot_words[2 * slot as usize] = first + 1;
                slot_words[2 * slot as usize + 1] = lists + to_word(list_words.len());

                list_words.push(to_word(on.len()));

                let (_, object) = placed(placement);
                let cells = to_word(object.masks.tiles[tile].recorded.len());

                for lamp in on {
                    let shadowed = lamps[lamp].1.shadow;

                    list_words.extend([
                        to_word(lamp),
                        if shadowed { corners } else { Self::NO_CORNERS },
                    ]);

                    if shadowed {
                        page_fills.push(LampTile {
                            lamp,
                            placement,
                            tile,
                            first: corners,
                        });

                        corners += cells;
                    }
                }
            }

            page.extend(slot_words);
            page.extend(list_words);
            page.resize((corners + TileMasks::SPARE - start) as usize, 0);

            words.push(page);
            fills.push(page_fills);
        }

        Ok(LampLayout {
            start,
            words,
            fills,
        })
    }

    /// Writes each page's lamp words in its buffer of `lit`, which lays out
    /// `tiles`' words, and fills the corners of `lamps` that cast shadows.
    /// Errors if a lamp lies out of a placement's grid range, or if a
    /// dispatch's submit or its wait fails.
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

        if self.fills.iter().all(Vec::is_empty) {
            return Ok(());
        }

        let cache = gpu.pipelines.as_ref().map(SavedPipelines::cache);
        let fill = LampFill::new(&gpu.device, cache, tiles, lamps)?;

        for (fills, buffer) in self.fills.iter().zip(lit) {
            fill.fill(gpu, tiles, fills, buffer)?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::{Error, LampLayout, LitLayout, TileMasks, TileScene, ViewLights, ViewPages};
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

            assert_eq!(word(list), 1);
            assert_eq!([word(list + 1), word(list + 2)], [0, fill.first]);
        }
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
