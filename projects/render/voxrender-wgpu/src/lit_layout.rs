use crate::{BObjectTile, BTilePlacement, LampLayout, TileMasks, TileScene, ViewPages, to_word};
use branded_id::{IdRange, IdVec, UsizeId};

/// Where a view's lit words lie, a buffer a page. A page holds each tile's
/// [`heads`](Self::heads) and record cells' words, then its glass cells'
/// words and [`TileMasks::SPARE`] words. The tints and the lamps' words
/// follow.
pub struct LitLayout {
    /// The first of each placement's words in its page's.
    pub places: IdVec<BTilePlacement, u32>,

    /// The head words before each tile's record cells' words.
    pub heads: u32,

    /// The first word of each glass tile of each placement in its page's.
    pub glass: IdVec<BTilePlacement, IdVec<BObjectTile, u32>>,

    /// Each page's placements, in the order their words lie in.
    pub placed: Vec<Vec<UsizeId<BTilePlacement>>>,

    /// How many words each page's cells take.
    pub cells: Vec<u32>,

    /// How far past a record cell's word its tint lies, for a scene the
    /// sun's light takes a tint in. A tint lies as far in every page.
    pub tints: Option<u32>,

    /// Where the words of the scene's point and spot lights lie, for a
    /// scene with one.
    pub lamps: Option<LampLayout>,
}

impl LitLayout {
    /// Lays out the lit words of `tiles`' placements in `pages`, with
    /// `heads` words before each tile's. A `tinted` layout leaves room for
    /// each record cell's tint.
    pub fn new(tiles: &TileScene, pages: &ViewPages, tinted: bool, heads: u32) -> Self {
        let placements = &tiles.placements;
        let object = |placement: UsizeId<BTilePlacement>| placements[placement].object;
        let mut places = IdVec::from_vec(vec![0; placements.len()]);
        let mut glass = IdVec::from_vec(vec![IdVec::new(); placements.len()]);
        let mut placed = Vec::new();
        let mut cells = Vec::new();

        for page in 0..pages.count {
            let held: Vec<_> = IdRange::from_len(placements.len())
                .filter(|&placement| pages.of[object(placement)].to_usize() == page)
                .collect();

            let mut words = 0;

            for &placement in &held {
                let tiles = &tiles.objects[object(placement)].masks.tiles;

                places[placement] = to_word(words);

                words += (tiles.iter())
                    .map(|tile| heads as usize + tile.recorded.len())
                    .sum::<usize>();
            }

            for &placement in &held {
                let tiles = &tiles.objects[object(placement)].glass.tiles;

                let firsts = tiles.iter().map(|tile| {
                    let first = to_word(words);

                    words += tile.cells.len();

                    first
                });

                glass[placement] = IdVec::from_vec(firsts.collect());
            }

            placed.push(held);
            cells.push(to_word(words));
        }

        let most = cells.iter().max().expect("a view has a page");

        LitLayout {
            places,
            heads,
            glass,
            tints: tinted.then(|| most + TileMasks::SPARE),
            placed,
            cells,
            lamps: None,
        }
    }

    /// The first record cell's word of `placement`'s tile `tile`.
    pub fn tile_first(
        &self,
        tiles: &TileScene,
        placement: UsizeId<BTilePlacement>,
        tile: UsizeId<BObjectTile>,
    ) -> u32 {
        let masks = &tiles.objects[tiles.placements[placement].object].masks;
        let before = masks.words[(masks.tiles[tile].offset + TileMasks::FIRST) as usize];

        self.places[placement] + before + self.heads * (to_word(tile.to_usize()) + 1)
    }

    /// The runs of `placement`'s record cells' words: each run's first word,
    /// then its count.
    pub fn record_runs(
        &self,
        tiles: &TileScene,
        placement: UsizeId<BTilePlacement>,
    ) -> Vec<(usize, usize)> {
        let object = &tiles.objects[tiles.placements[placement].object];
        let mut word = self.places[placement] as usize;
        let mut runs: Vec<(usize, usize)> = Vec::new();

        for tile in &object.masks.tiles {
            word += self.heads as usize;

            let count = tile.recorded.len();

            match runs.last_mut() {
                Some((first, held)) if *first + *held == word => *held += count,
                _ => runs.push((word, count)),
            }

            word += count;
        }

        runs
    }

    /// The words of page `page` before the lamps': its cells', its spare
    /// ones, and the tints'.
    pub fn cell_words(&self, page: usize) -> u32 {
        self.tints.unwrap_or(0) + self.cells[page] + TileMasks::SPARE
    }

    /// The words of the buffer that holds page `page`.
    pub fn words(&self, page: usize) -> u32 {
        match &self.lamps {
            Some(lamps) => lamps.start + to_word(lamps.words[page].len()),
            None => self.cell_words(page),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{LampLayout, LitLayout, TileScene, ViewPages, fixtures::torch_hall_scene};
    use branded_id::IteratorExt;
    use voxrender::RenderShadow;

    #[test]
    fn heads_split_a_placements_record_runs() {
        let scene = torch_hall_scene(Some(RenderShadow::PerCorner));
        let tiles = TileScene::of(&scene, false, false).unwrap();
        let pages = ViewPages::new(&tiles, [], 1 << 30, false).unwrap();

        // Whether some placement's runs split.
        let mut split = false;

        for heads in [0, LampLayout::HEADS] {
            let layout = LitLayout::new(&tiles, &pages, false, heads);

            for (placement, placed) in tiles.placements.iter().enumerate_ids() {
                let masks = &tiles.objects[placed.object].masks;

                let runs: Vec<(usize, usize)> = if heads == 0 {
                    let cells = masks.tiles.iter().map(|tile| tile.recorded.len()).sum();

                    vec![(layout.places[placement] as usize, cells)]
                } else {
                    (masks.tiles.iter().enumerate_ids())
                        .map(|(index, tile)| {
                            let first = layout.tile_first(&tiles, placement, index) as usize;

                            (first, tile.recorded.len())
                        })
                        .collect()
                };

                split |= runs.len() > 1;

                assert_eq!(layout.record_runs(&tiles, placement), runs);
            }
        }

        assert!(split);
    }
}
