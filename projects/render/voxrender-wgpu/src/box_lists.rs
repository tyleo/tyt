use crate::{BViewBox, BoxOrder, DetailTree, SightCover, ViewBoxes};
use branded_id::{IdVec, UsizeId};

/// A view's boxes as a sort reads them. Nothing in them changes once the
/// view stands, so the view shares them with the thread that sorts.
pub struct BoxLists {
    pub marched: ViewBoxes,

    pub solid: ViewBoxes,

    /// The boxes around each tile's surfaces between materials that pass
    /// light.
    pub glass: ViewBoxes,

    /// Whether each marched box shares space with another placement's box.
    pub crossing: IdVec<BViewBox, bool>,

    /// Whether each solid box holds stray cells. The others are slabs.
    pub stray: IdVec<BViewBox, bool>,

    /// The scene's tiles at each level, where its objects keep coarser
    /// copies.
    pub detail: Option<DetailTree>,

    /// How many pages hold the scene's tiles.
    pub pages: usize,

    /// Whether the scene blooms. A sort then lists the glowing boxes for
    /// the halo's draw.
    pub glows: bool,
}

impl BoxLists {
    /// The lists' places, as a [`DetailTree`] counts them. A
    /// [`BoxHide`](crate::BoxHide) tests the first two.
    pub const MARCHED: usize = 0;
    pub const SOLID: usize = 1;
    pub const GLASS: usize = 2;

    /// The place of the list that holds the boxes of opaque part `part`.
    pub fn list_of(part: usize) -> usize {
        let solid = (BoxOrder::STRAY..BoxOrder::FRONT).contains(&part)
            || (BoxOrder::SLAB..BoxOrder::CROSSED).contains(&part);

        if solid { Self::SOLID } else { Self::MARCHED }
    }

    /// The list at place `list`.
    pub fn boxes(&self, list: usize) -> &ViewBoxes {
        [&self.marched, &self.solid, &self.glass][list]
    }

    /// Sorts the boxes nearest to `head` first into `order`, whose cover
    /// reaches `covered` from `head`. Where the scene keeps coarser copies,
    /// the boxes that draw are those [`DetailTree::select`] picks under
    /// `finest`. The boxes outside `sight` leave the order.
    pub fn sort(
        &self,
        head: [f32; 3],
        covered: f32,
        finest: f32,
        sight: &SightCover,
        order: &mut BoxOrder,
    ) {
        let BoxOrder {
            from,
            covered: cover,
            finest: picked,
            sight: seen,
            words,
            runs,
            boxes,
            glow,
            glow_runs,
            shown,
            parts,
            solid_keys,
            marched_keys,
            glass_keys,
            spare_keys,
            spare_boxes,
        } = order;

        *from = head;
        *cover = covered;
        *picked = finest;
        *seen = *sight;

        // An eye within the cover sees no box outside the sight.
        let sees = |bounds: &[f32; 6]| sight.sees(head, covered, bounds);

        let shown = self.detail.as_ref().map(|detail| {
            detail.select(head, finest, sees, shown);

            &*shown
        });

        let shown = |list: usize| shown.map(|shown| shown[list].as_slice());
        let (solid, marched, glass) = (&self.solid, &self.marched, &self.glass);

        let solid_shown = shown(Self::SOLID);

        solid.nearest_first(solid_shown, head, covered, sees, solid_keys, spare_keys);

        let near = marched.nearest_first(
            shown(Self::MARCHED),
            head,
            covered,
            sees,
            marched_keys,
            spare_keys,
        );

        for part in parts.iter_mut() {
            part.clear();
        }

        for (at, &key) in marched_keys.iter().enumerate() {
            let index = ViewBoxes::index_of(key);
            let near = at < near;
            let mirror = usize::from(marched.mirror[index]);

            if self.crossing[index] {
                if near {
                    parts[BoxOrder::HELD].push(index);
                }

                parts[BoxOrder::CROSSED + mirror].push(index);
            } else if near {
                parts[BoxOrder::INSIDE].push(index);
            } else {
                parts[BoxOrder::FRONT + mirror].push(index);
            }
        }

        for &key in solid_keys.iter() {
            let index = ViewBoxes::index_of(key);
            let mirror = usize::from(solid.mirror[index]);

            let part = if self.stray[index] {
                BoxOrder::STRAY
            } else {
                BoxOrder::SLAB
            };

            parts[part + mirror].push(index);
        }

        words.clear();
        runs.clear();
        boxes.clear();

        for (part, indices) in parts.iter_mut().enumerate() {
            let list = self.boxes(Self::list_of(part));

            list.by_page(indices, self.pages, spare_boxes);
            list.deal_in_order(indices.iter().copied(), part, words, runs);
            boxes.extend_from_slice(indices);
        }

        if !glass.words.is_empty() {
            let glass_shown = shown(Self::GLASS);
            let near =
                glass.nearest_first(glass_shown, head, covered, sees, glass_keys, spare_keys);

            for (part, keys) in [
                (BoxOrder::PARTS, &glass_keys[..]),
                (BoxOrder::PARTS + 1, &glass_keys[..near]),
            ] {
                let farthest_first = keys.iter().rev().map(|&key| ViewBoxes::index_of(key));

                glass.deal_in_order(farthest_first, part, words, runs);
            }
        }

        glow.clear();
        glow_runs.clear();

        if !self.glows {
            return;
        }

        // The glowing boxes take the view's parts for the halo's draw.
        let (near, far) = marched_keys.split_at(near);

        let glowing = |boxes: &ViewBoxes, keys: &[u64], crosses: Option<bool>| {
            (keys.iter().map(|&key| ViewBoxes::index_of(key)))
                .filter(|&index| crosses.is_none_or(|crosses| self.crossing[index] == crosses))
                .filter(|&index| boxes.glow[index])
                .collect::<Vec<UsizeId<BViewBox>>>()
        };

        // Each of the halo's parts with its boxes.
        let lists = [
            (marched, glowing(marched, near, Some(true))),
            (marched, glowing(marched, near, Some(false))),
            (solid, glowing(solid, solid_keys, None)),
            (marched, glowing(marched, far, Some(false))),
            (marched, glowing(marched, marched_keys, Some(true))),
        ];

        for (part, (boxes, mut indices)) in lists.into_iter().enumerate() {
            boxes.by_page(&mut indices, self.pages, spare_boxes);
            boxes.deal_in_order(indices.into_iter(), part, glow, glow_runs);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{BoxOrder, BoxRun, BoxWords, SightCover, row_fields, row_lists};
    use branded_id::UsizeId;

    fn run(part: usize, page: usize, count: u32) -> BoxRun {
        BoxRun {
            part,
            page: UsizeId::from_usize(page),
            count,
        }
    }

    fn tiles(words: &[BoxWords]) -> Vec<u32> {
        words.iter().map(|words| words.tile).collect()
    }

    fn places(order: &BoxOrder) -> Vec<usize> {
        order.boxes.iter().map(|index| index.to_usize()).collect()
    }

    #[test]
    fn a_sort_deals_each_kind_of_box_to_its_part() {
        let mut order = BoxOrder::default();

        // The cover holds the marched boxes at 2 and 4 m. The one at 4 m
        // crosses another.
        row_lists().sort([0.0; 3], 4.5, 0.0, &SightCover::default(), &mut order);

        assert_eq!((order.from, order.covered), ([0.0; 3], 4.5));

        assert_eq!(
            order.runs,
            [
                run(BoxOrder::HELD, 0, 1),
                run(BoxOrder::INSIDE, 1, 1),
                run(BoxOrder::STRAY, 0, 1),
                run(BoxOrder::FRONT, 0, 1),
                run(BoxOrder::FRONT, 1, 1),
                run(BoxOrder::SLAB, 0, 1),
                run(BoxOrder::CROSSED, 0, 1),
                // The glass at 9 m draws before the glass at 7 m.
                run(BoxOrder::PARTS, 0, 1),
                run(BoxOrder::PARTS, 1, 1),
            ]
        );

        assert_eq!(places(&order), [1, 2, 1, 3, 0, 0, 1]);
        assert_eq!(tiles(&order.words), [1, 2, 1, 3, 0, 0, 1, 0, 1]);
    }

    #[test]
    fn a_far_box_on_an_earlier_page_draws_before_a_near_one_on_a_later_page() {
        let mut order = BoxOrder::default();

        // No marched box lies within the cover.
        row_lists().sort([0.0; 3], 1.0, 0.0, &SightCover::default(), &mut order);

        assert_eq!(
            order.runs[..3],
            [
                run(BoxOrder::STRAY, 0, 1),
                run(BoxOrder::FRONT, 0, 1),
                run(BoxOrder::FRONT, 1, 2),
            ]
        );
        assert_eq!(places(&order)[1..4], [3, 2, 0]);
    }

    #[test]
    fn glass_within_the_cover_draws_again_through_its_back_faces() {
        let mut order = BoxOrder::default();

        // The cover holds the glass at 7 m.
        row_lists().sort([0.0; 3], 7.5, 0.0, &SightCover::default(), &mut order);

        let glass = order.runs.len() - 3;

        assert_eq!(
            order.runs[glass..],
            [
                run(BoxOrder::PARTS, 0, 1),
                run(BoxOrder::PARTS, 1, 1),
                run(BoxOrder::PARTS + 1, 1, 1),
            ]
        );
        assert_eq!(tiles(&order.words[order.boxes.len()..]), [0, 1, 1]);
    }

    #[test]
    fn a_sort_deals_the_glowing_boxes_for_the_halo() {
        let mut order = BoxOrder::default();

        row_lists().sort([0.0; 3], 4.5, 0.0, &SightCover::default(), &mut order);

        // The near box 2, the solid box 1, then the far boxes 3 and 0.
        assert_eq!(tiles(&order.glow), [2, 1, 3, 0]);
        assert_eq!(
            order.glow_runs,
            [run(1, 1, 1), run(2, 0, 1), run(3, 0, 1), run(3, 1, 1)]
        );
    }

    #[test]
    fn a_sort_leaves_out_the_boxes_outside_its_sight() {
        let mut toward = BoxOrder::default();
        let mut away = BoxOrder::default();
        let mut every = BoxOrder::default();

        let sight = |yaw| SightCover::new(&row_fields(yaw), 0.0);

        row_lists().sort([0.0; 3], 0.5, 0.0, &sight(-90.0), &mut toward);
        row_lists().sort([0.0; 3], 0.5, 0.0, &sight(90.0), &mut away);
        row_lists().sort([0.0; 3], 0.5, 0.0, &SightCover::default(), &mut every);

        assert_eq!(toward.runs, every.runs);
        assert_eq!(tiles(&toward.words), tiles(&every.words));
        assert!(away.words.is_empty() && away.glow.is_empty());
    }

    #[test]
    fn a_sort_into_a_used_order_leaves_nothing_of_the_last() {
        let mut fresh = BoxOrder::default();
        let mut used = BoxOrder::default();

        row_lists().sort(
            [20.0, 0.0, 0.0],
            30.0,
            0.0,
            &SightCover::default(),
            &mut used,
        );
        row_lists().sort([0.0; 3], 4.5, 0.0, &SightCover::default(), &mut used);
        row_lists().sort([0.0; 3], 4.5, 0.0, &SightCover::default(), &mut fresh);

        assert_eq!(used.runs, fresh.runs);
        assert_eq!(used.boxes, fresh.boxes);
        assert_eq!(tiles(&used.words), tiles(&fresh.words));
        assert_eq!(used.glow_runs, fresh.glow_runs);
        assert_eq!(tiles(&used.glow), tiles(&fresh.glow));
    }
}
