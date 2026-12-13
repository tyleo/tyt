use crate::{BViewBox, BViewPage, BoxRun, BoxWords, PlacedBox, sort_keys, squared_distance};
use branded_id::{IdRange, IdVec, UsizeId};
use std::mem;

/// One list of a view's boxes, laid out by part because a sort reads every
/// box's bounds and little else.
#[derive(Default)]
pub struct ViewBoxes {
    /// The low and then the high corner of the world box around each box.
    pub bounds: IdVec<BViewBox, [f32; 6]>,

    pub words: IdVec<BViewBox, BoxWords>,

    /// The page that holds each box's tile.
    pub page: IdVec<BViewBox, UsizeId<BViewPage>>,

    /// Whether each box's fragments can cast a mirror ray.
    pub mirror: IdVec<BViewBox, bool>,

    /// Whether each box's fragments can meet an emission that blooms.
    pub glow: IdVec<BViewBox, bool>,
}

impl ViewBoxes {
    pub fn push(
        &mut self,
        placed: &PlacedBox,
        words: BoxWords,
        page: UsizeId<BViewPage>,
        mirror: bool,
        glow: bool,
    ) {
        let (low, high) = placed.world();
        let [low_x, low_y, low_z] = low.as_vec3().to_array();
        let [high_x, high_y, high_z] = high.as_vec3().to_array();

        self.bounds
            .push([low_x, low_y, low_z, high_x, high_y, high_z]);
        self.words.push(words);
        self.page.push(page);
        self.mirror.push(mirror);
        self.glow.push(glow);
    }

    /// The box a sort's `key` holds.
    pub fn index_of(key: u64) -> UsizeId<BViewBox> {
        UsizeId::from_usize((key & 0xffff_ffff) as usize)
    }

    /// Fills `keys` with a key per box, nearest to `point` first, and
    /// returns how many boxes lie within `reach` of `point`. A key holds the
    /// bits of its box's squared distance above the box's index. With
    /// `shown`, only those boxes take a key. A box whose bounds `sees`
    /// refuses takes none.
    pub fn nearest_first(
        &self,
        shown: Option<&[UsizeId<BViewBox>]>,
        point: [f32; 3],
        reach: f32,
        sees: impl Fn(&[f32; 6]) -> bool,
        keys: &mut Vec<u64>,
        spare: &mut Vec<u64>,
    ) -> usize {
        keys.clear();

        // A square is no less than zero, so its bits order as it does.
        let key = |index: UsizeId<BViewBox>| {
            let square = squared_distance(&self.bounds[index], point);

            u64::from(square.to_bits()) << 32 | index.to_usize() as u64
        };

        let seen = |index: &UsizeId<BViewBox>| sees(&self.bounds[*index]);

        match shown {
            Some(shown) => keys.extend(shown.iter().copied().filter(seen).map(key)),
            None => keys.extend(IdRange::from_len(self.bounds.len()).filter(seen).map(key)),
        }

        sort_keys(keys, spare);
        keys.partition_point(|&key| f32::from_bits((key >> 32) as u32) <= reach * reach)
    }

    /// Orders `indices` a page at a time for a view of `pages` pages. A
    /// page's boxes keep their order. `spare` gives the room.
    pub fn by_page(
        &self,
        indices: &mut Vec<UsizeId<BViewBox>>,
        pages: usize,
        spare: &mut Vec<UsizeId<BViewBox>>,
    ) {
        // How many of the boxes each page holds, then where its next box
        // goes.
        let mut next = IdVec::<BViewPage, usize>::from_vec(vec![0; pages]);

        for &index in indices.iter() {
            next[self.page[index]] += 1;
        }

        let mut before = 0;

        for start in next.iter_mut() {
            before += mem::replace(start, before);
        }

        spare.clear();
        spare.resize(indices.len(), UsizeId::from_usize(0));

        for &index in indices.iter() {
            let at = &mut next[self.page[index]];

            spare[*at] = index;
            *at += 1;
        }

        mem::swap(indices, spare);
    }

    /// Appends the boxes at `indices` to `sorted` in order, and a run of
    /// `part` to `runs` for each stretch of them that one page holds.
    pub fn deal_in_order(
        &self,
        indices: impl Iterator<Item = UsizeId<BViewBox>>,
        part: usize,
        sorted: &mut Vec<BoxWords>,
        runs: &mut Vec<BoxRun>,
    ) {
        // Whether a run of this call is the last of `runs`.
        let mut open = false;

        for index in indices {
            let page = self.page[index];

            sorted.push(self.words[index]);

            match runs.last_mut().filter(|run| open && run.page == page) {
                Some(run) => run.count += 1,
                None => runs.push(BoxRun {
                    part,
                    page,
                    count: 1,
                }),
            }

            open = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{BViewBox, BoxRun, row_lists};
    use branded_id::UsizeId;

    fn indices(places: &[usize]) -> Vec<UsizeId<BViewBox>> {
        places
            .iter()
            .map(|&place| UsizeId::from_usize(place))
            .collect()
    }

    #[test]
    fn boxes_order_a_page_at_a_time_and_keep_their_order_within_one() {
        // Boxes 0 and 2 lie on page 1, and boxes 1 and 3 on page 0.
        let marched = row_lists().marched;
        let mut ordered = indices(&[2, 3, 0, 1]);

        marched.by_page(&mut ordered, 2, &mut Vec::new());

        assert_eq!(ordered, indices(&[3, 1, 2, 0]));
    }

    #[test]
    fn boxes_dealt_in_order_take_a_run_for_each_stretch_on_one_page() {
        let marched = row_lists().marched;
        let mut sorted = Vec::new();
        let mut runs = Vec::new();

        marched.deal_in_order(
            indices(&[3, 1, 2, 3]).into_iter(),
            7,
            &mut sorted,
            &mut runs,
        );

        let run = |page, count| BoxRun {
            part: 7,
            page: UsizeId::from_usize(page),
            count,
        };

        assert_eq!(runs, [run(0, 2), run(1, 1), run(0, 1)]);

        // A later deal starts a run of its own on the last run's page.
        marched.deal_in_order(indices(&[1]).into_iter(), 7, &mut sorted, &mut runs);

        assert_eq!(runs[3..], [run(0, 1)]);

        let tiles: Vec<_> = sorted.iter().map(|words| words.tile).collect();

        assert_eq!(tiles, [3, 1, 2, 3, 1]);
    }
}
