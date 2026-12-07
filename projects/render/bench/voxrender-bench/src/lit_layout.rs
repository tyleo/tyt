use crate::{BObjectTile, BTilePlacement, TileMasks, TileScene, ViewPages, to_word};
use branded_id::{IdRange, IdVec, UsizeId};

/// Where a view's lit words lie, a buffer a page. A page holds a word for
/// each record cell of each of its placements' tiles, then one for each of
/// their glass cells, then [`TileMasks::SPARE`] words. A hit the depth
/// test drops can read those past its tile's last record cell's.
pub struct LitLayout {
    /// The first of each placement's words in its page's.
    pub places: IdVec<BTilePlacement, u32>,

    /// The first word of each glass tile of each placement in its page's.
    pub glass: IdVec<BTilePlacement, IdVec<BObjectTile, u32>>,

    /// Each page's placements, in the order their words lie in.
    pub placed: Vec<Vec<UsizeId<BTilePlacement>>>,

    /// How many words each page's cells take.
    pub cells: Vec<u32>,

    /// How far past a record cell's word its tint lies, for a scene the
    /// sun's light takes a tint in. A tint lies as far in every page.
    pub tints: Option<u32>,
}

impl LitLayout {
    /// Lays out the lit words of `tiles`' placements in `pages`. A `tinted`
    /// layout leaves room for each record cell's tint.
    pub fn new(tiles: &TileScene, pages: &ViewPages, tinted: bool) -> Self {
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
                words += tiles.iter().map(|tile| tile.recorded.len()).sum::<usize>();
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
            glass,
            tints: tinted.then(|| most + TileMasks::SPARE),
            placed,
            cells,
        }
    }

    /// The words of the buffer that holds page `page`: its cells', its
    /// spare ones, and the tints'.
    pub fn words(&self, page: usize) -> u32 {
        self.tints.unwrap_or(0) + self.cells[page] + TileMasks::SPARE
    }
}
