use crate::{
    BTilePlacement, BViewBox, BViewPage, BoxGrid, BoxOrder, BoxRun, BoxWords, HIT_PARTS, MoverBox,
    PlacedBox, SortedBoxes,
};
use branded_id::UsizeId;
use ty_math::{TyMatrix4x4F64, TyTransformF64, TyVector3F64};

/// A view's placements that move, and the boxes each frame draws for them.
/// A mover's boxes draw apart from the sorted boxes, and so does each
/// marched box of another placement that shares space with one. Each such
/// marched box writes its hit's depth for the depth test to order.
pub struct ViewMovers {
    /// Each mover's placement and its object's shift, which sets where its
    /// grid's first cell lies.
    pub placements: Vec<(UsizeId<BTilePlacement>, TyVector3F64)>,

    /// Whether a mover moved since the last [`update`](Self::update).
    pub moved: bool,

    /// The movers' marched and solid boxes.
    marched: Vec<MoverBox>,
    solid: Vec<MoverBox>,

    /// The sorted marched boxes, and a grid over them.
    fixed: SortedBoxes,
    grid: BoxGrid,

    /// The sorted marched boxes that share space with a mover's box, in
    /// order.
    pub touched: Vec<UsizeId<BViewBox>>,

    /// The frame's boxes in draw order, and their runs.
    pub words: Vec<BoxWords>,
    pub runs: Vec<BoxRun>,

    /// Room the frame works in. A drawn box holds its kind's part among the
    /// sorted boxes' and its mirror flag.
    found: Vec<u32>,
    drawn: Vec<(usize, bool, UsizeId<BViewPage>, f64, BoxWords)>,
}

impl ViewMovers {
    /// The movers of a view.
    ///
    /// # Arguments
    ///
    /// 1. `placements`: each mover's placement and its object's shift
    /// 2. `marched`, `solid`: the movers' boxes
    pub fn new(
        placements: Vec<(UsizeId<BTilePlacement>, TyVector3F64)>,
        marched: Vec<MoverBox>,
        solid: Vec<MoverBox>,
        fixed: SortedBoxes,
    ) -> Self {
        let bounds: Vec<_> = fixed.marched.iter().map(PlacedBox::world).collect();

        ViewMovers {
            placements,
            moved: true,
            grid: BoxGrid::new(&bounds),
            marched,
            solid,
            fixed,
            touched: Vec::new(),
            words: Vec::new(),
            runs: Vec::new(),
            found: Vec::new(),
            drawn: Vec::new(),
        }
    }

    /// The movers' marched boxes.
    pub fn marched(&self) -> &[MoverBox] {
        &self.marched
    }

    /// The movers' solid boxes.
    pub fn solid(&self) -> &[MoverBox] {
        &self.solid
    }

    /// Readies the frame's boxes for movers where `placements` stand them
    /// and a head at `head`. A marched box within `reach` of the head can
    /// hold an eye. Each part of the frame's boxes takes them nearest
    /// first. The marched boxes draw through the parts from `hit_first` on,
    /// as [`HIT_PARTS`] lays them out.
    pub fn update(
        &mut self,
        placements: &[(TyTransformF64, TyMatrix4x4F64)],
        head: TyVector3F64,
        reach: f64,
        hit_first: usize,
    ) {
        if self.moved {
            for mover in self.marched.iter_mut().chain(&mut self.solid) {
                let (transform, _) = &placements[mover.built.placement.to_usize_id().to_usize()];

                mover.now = mover.built.moved_to(transform);
            }

            self.touched.clear();

            for mover in self.marched.iter().chain(&self.solid) {
                let (low, high) = mover.now.world();

                self.grid.near(low, high, &mut self.found);

                let touched = (self.found.iter())
                    .filter(|&&index| self.fixed.marched[index as usize].crosses(&mover.now))
                    .map(|&index| UsizeId::from_usize(index as usize));

                self.touched.extend(touched);
            }

            self.touched.sort_unstable();
            self.touched.dedup();
            self.moved = false;
        }

        self.drawn.clear();

        let near = |placed: &PlacedBox| {
            let (low, high) = placed.world();

            (head.clamp(low, high) - head).length() <= reach
        };

        let distance = |placed: &PlacedBox| {
            let (low, high) = placed.world();

            (head.clamp(low, high) - head).length()
        };

        // The marched boxes: the movers', then the sorted ones they touch.
        let count = self.marched.len() + self.touched.len();

        for at in 0..count {
            let fixed = at
                .checked_sub(self.marched.len())
                .map(|at| self.touched[at]);

            let (placed, words, page, crossing, mirror) = match fixed {
                Some(index) => {
                    let at = index.to_usize();
                    let fixed = &self.fixed;

                    (
                        &fixed.marched[at],
                        fixed.words[at],
                        fixed.pages[at],
                        fixed.crossed[at],
                        fixed.mirrors[at],
                    )
                }

                None => {
                    let mover = &self.marched[at];

                    (&mover.now, mover.words, mover.page, false, mover.mirror)
                }
            };

            let parts: &[usize] = match (crossing, near(placed)) {
                (true, true) => &[BoxOrder::HELD, BoxOrder::CROSSED],
                (true, false) => &[BoxOrder::CROSSED],
                (false, true) => &[BoxOrder::INSIDE],
                (false, false) => &[BoxOrder::FRONT],
            };

            for &part in parts {
                (self.drawn).push((part, mirror, page, distance(placed), words));
            }
        }

        for mover in &self.solid {
            let part = if mover.stray {
                BoxOrder::STRAY
            } else {
                BoxOrder::SLAB
            };

            let distance = distance(&mover.now);

            (self.drawn).push((part, mover.mirror, mover.page, distance, mover.words));
        }

        self.drawn
            .sort_by(|a, b| ((a.0, a.1, a.2).cmp(&(b.0, b.1, b.2))).then(a.3.total_cmp(&b.3)));

        self.words.clear();
        self.runs.clear();

        for &(part, mirror, page, _, words) in &self.drawn {
            let mirror = usize::from(mirror);

            // A marched box draws through its kind's hit parts and a solid box
            // through its kind's opaque parts.
            let part = match HIT_PARTS.iter().position(|&(_, kind)| kind == part) {
                Some(hit) => hit_first + 2 * hit + mirror,
                None => part + mirror,
            };

            match self.runs.last_mut() {
                Some(run) if run.part == part && run.page == page => run.count += 1,
                _ => self.runs.push(BoxRun {
                    part,
                    page,
                    count: 1,
                }),
            }

            self.words.push(words);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        BoxOrder, BoxWords, HIT_PARTS, MoverBox, PlacedBox, SortedBoxes, TileScene, ViewMovers,
        fixtures::moving_cubes,
    };
    use branded_id::UsizeId;
    use bytemuck::Zeroable;
    use ty_math::{TyMatrix4x4F64, TyTransformF64, TyVector3F64};

    /// The first of the parts that draw a hit at its own depth, past the
    /// view's opaque ones.
    const HIT_FIRST: usize = BoxOrder::PARTS;

    /// S6's movers `seconds` into its motion, readied for a head far from
    /// every box, with the sorted marched boxes they draw apart from.
    fn movers_at(seconds: f64) -> (ViewMovers, Vec<PlacedBox>) {
        let (scene, motion) = moving_cubes(false);
        let mut tiles = TileScene::of(&scene, true, false).unwrap();

        motion.mark(&mut tiles);

        let moves = |placed: &PlacedBox| tiles.movers.contains(&placed.placement.to_usize_id());

        let (moving_marched, marched): (Vec<_>, Vec<_>) =
            PlacedBox::list(&tiles, |object| &object.masks.boxes)
                .into_iter()
                .partition(moves);

        let (moving_solid, solid): (Vec<_>, Vec<_>) =
            PlacedBox::list(&tiles, |object| &object.masks.solids)
                .into_iter()
                .partition(moves);

        let sorted_crossers = PlacedBox::crossers(&marched, &solid);

        let mover = |placed: &PlacedBox| MoverBox {
            built: placed.clone(),
            now: placed.clone(),
            words: BoxWords::zeroed(),
            page: UsizeId::from_usize(0),
            mirror: false,
            stray: false,
        };

        let shift = |placement: UsizeId<_>| {
            tiles.objects[tiles.placements[placement].object]
                .shift
                .as_dvec3()
        };

        let fixed = SortedBoxes {
            marched: marched.clone(),
            words: vec![BoxWords::zeroed(); marched.len()],
            crossed: sorted_crossers
                .iter()
                .map(|crossers| !crossers.is_empty())
                .collect(),
            pages: vec![UsizeId::from_usize(0); marched.len()],
            mirrors: vec![false; marched.len()],
        };

        let mut movers = ViewMovers::new(
            (tiles.movers.iter())
                .map(|&placement| (placement, shift(placement)))
                .collect(),
            moving_marched.iter().map(mover).collect(),
            moving_solid.iter().map(mover).collect(),
            fixed,
        );

        // Each placement's grid transform, the movers' where the motion
        // has them.
        let mut placements: Vec<_> = tiles
            .placements
            .iter()
            .map(|placed| placed.transform)
            .collect();

        for (id, transform) in motion.at(seconds) {
            let placement = tiles.placed[&id];
            let position = transform.transform_point(-shift(placement));

            placements[placement.to_usize()] =
                TyTransformF64::new(position, transform.rotation, transform.scale);
        }

        let placements: Vec<_> = (placements.into_iter())
            .map(|transform| (transform, TyMatrix4x4F64::IDENTITY))
            .collect();

        movers.update(&placements, TyVector3F64::splat(100.0), 0.0, HIT_FIRST);

        (movers, marched)
    }

    #[test]
    fn a_frame_draws_apart_each_sorted_box_a_mover_shares_space_with() {
        let (movers, marched) = movers_at(8.0);

        let touched: Vec<_> = (0..marched.len())
            .filter(|&at| {
                (movers.marched().iter().chain(movers.solid()))
                    .any(|mover| mover.now.crosses(&marched[at]))
            })
            .map(UsizeId::from_usize)
            .collect();

        assert!(
            !touched.is_empty(),
            "the cubes pass through the room's boxes"
        );
        assert_eq!(movers.touched, touched);

        // A head far off sees each marched box through one part.
        let held: u32 = movers.runs.iter().map(|run| run.count).sum();
        let marched_runs = movers.runs.iter().filter(|run| run.part >= HIT_FIRST);
        let marched_count: u32 = marched_runs.map(|run| run.count).sum();

        assert_eq!(held as usize, movers.words.len());
        assert_eq!(
            marched_count as usize,
            movers.marched().len() + touched.len()
        );

        for run in &movers.runs {
            let hit = run.part >= HIT_FIRST && run.part < HIT_FIRST + 2 * HIT_PARTS.len();

            assert!(hit || run.part == BoxOrder::SLAB, "part {}", run.part);
        }
    }
}
