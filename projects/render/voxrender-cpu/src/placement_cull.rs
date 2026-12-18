use crate::{LightCull, placement_bounds};
use branded_id::U32Id;
use std::array;
use ty_math::TyVector3F64;
use voxrender::{
    BRenderPlacement, RenderLight, RenderScene, ShadowTarget, grid_point, quantize_point,
};

/// The most a quantized ray strays from its world ray, as a share of the
/// distance it runs, before a placement's stretch. A direction keeps 16
/// bits, so the true share stays near 2^-15.
const STRAY: f64 = 1.0 / 4096.0;

/// The cells a ray's box test widens each placement's box by, past the
/// stray.
const MARGIN_CELLS: f64 = 2.0;

/// The most placements one leaf of the tree holds.
const LEAF: usize = 4;

/// The bins along each axis a split weighs.
const BINS: usize = 16;

/// The depth past which every split halves its placements. A tree over fewer
/// than 2^32 placements then stays within [`DEPTH`].
const SPLIT_DEPTH: usize = 32;

/// The deepest a tree over fewer than 2^32 placements reaches.
const DEPTH: usize = 64;

/// A tree over a scene's placements' boxes in world space. A ray cannot
/// enter the grid of a placement whose box it misses, once the box widens
/// past what quantization strays. The ray's walk then skips that placement.
pub struct PlacementCull {
    /// The placements in the scene's order.
    ids: Vec<U32Id<BRenderPlacement>>,

    /// The tree's nodes in depth-first order, so a node's first child
    /// follows it.
    nodes: Vec<Node>,

    /// The leaves' placements, as indices into `ids`.
    leaves: Vec<u32>,

    /// The box of each placement in the scene's order.
    boxes: Vec<(TyVector3F64, TyVector3F64)>,

    /// A grid for each directional light.
    lights: Vec<LightCull>,

    /// The largest side of any placement's cell, in meters.
    cell: f64,

    /// The center of the box around every placement.
    center: TyVector3F64,

    /// The distance from `center` to that box's corners.
    radius: f64,

    /// The most any placement's scale stretches one axis over another.
    stretch: f64,

    /// Whether a ray tests the tree. A scene whose boxes are not finite
    /// walks every placement.
    culls: bool,

    /// Whether a shadow or mirror ray tests the tree. It holds when every
    /// point of the scene and every light lies within each placement's
    /// grid range. A shadow ray that skips a placement then skips no range
    /// error.
    culls_secondary: bool,
}

/// A node of the tree, a leaf when `count` is above zero.
struct Node {
    min: TyVector3F64,

    max: TyVector3F64,

    /// A leaf's first placement in `leaves`, or an inner node's second
    /// child.
    start: u32,

    count: u32,
}

impl PlacementCull {
    /// The tree over `scene`'s placements.
    pub fn new(scene: &RenderScene) -> Self {
        let mut ids = Vec::new();
        let mut boxes = Vec::new();
        let mut cell: f64 = 0.0;
        let mut stretch: f64 = 1.0;

        for (placement_id, placement) in scene.iter_placements() {
            let transform = &placement.transform;
            let bounds = placement_bounds(scene, placement).as_dvec3();
            let corners = (0..8).map(|corner| {
                let at = TyVector3F64::from_array(array::from_fn(|a| {
                    if corner & (1 << a) == 0 {
                        0.0
                    } else {
                        bounds[a]
                    }
                }));

                transform.transform_point(at)
            });

            let (min, max) = corners.fold(
                (TyVector3F64::INFINITY, TyVector3F64::NEG_INFINITY),
                |(min, max), corner| (min.min(corner), max.max(corner)),
            );

            let scale = transform.scale.abs();

            cell = cell.max(scale.max_element());
            stretch = stretch.max(scale.max_element() / scale.min_element());
            ids.push(placement_id);
            boxes.push((min, max));
        }

        let (min, max) = boxes.iter().fold(
            (TyVector3F64::INFINITY, TyVector3F64::NEG_INFINITY),
            |(low, high), &(min, max)| (low.min(min), high.max(max)),
        );

        let center = (min + max) * 0.5;
        let radius = (max - center).length();

        let finite = boxes
            .iter()
            .all(|(min, max)| min.is_finite() && max.is_finite())
            && cell.is_finite()
            && stretch.is_finite();

        let mut cull = PlacementCull {
            ids,
            nodes: Vec::new(),
            leaves: Vec::new(),
            boxes: Vec::new(),
            lights: Vec::new(),
            cell,
            center,
            radius,
            stretch,
            culls: finite && !boxes.is_empty(),
            culls_secondary: false,
        };

        if cull.culls {
            let mut order: Vec<u32> = (0..boxes.len() as u32).collect();

            cull.build(&boxes, &mut order, 0, 0);
            cull.leaves = order;
            cull.culls_secondary = within_range(scene, &cull, min, max);

            // A shadow ray starts within `radius` of `center`, so `reach`
            // widens its boxes by no more than this margin.
            let margin = MARGIN_CELLS * cull.cell + 2.0 * cull.radius * STRAY * cull.stretch;

            cull.lights = scene
                .iter_lights()
                .filter_map(|(_, light)| match (light, light.shadow_target()) {
                    (RenderLight::Directional { .. }, Some(ShadowTarget::Direction(toward))) => {
                        Some(LightCull::new(toward, &boxes, margin))
                    }

                    _ => None,
                })
                .collect();

            cull.boxes = boxes;
        }

        cull
    }

    /// The placement at `index` in the scene's order.
    pub fn id(&self, index: usize) -> U32Id<BRenderPlacement> {
        self.ids[index]
    }

    /// Whether a shadow or mirror ray can skip placements.
    pub fn culls_secondary(&self) -> bool {
        self.culls_secondary
    }

    /// Fills `reached` with the indices, in the scene's order, of the
    /// placements whose grids a ray from `origin` along `direction` can
    /// enter. A ray that goes nowhere reaches the placements around its
    /// origin.
    pub fn reach(&self, origin: TyVector3F64, direction: TyVector3F64, reached: &mut Vec<usize>) {
        reached.clear();

        if !self.culls {
            reached.extend(0..self.ids.len());

            return;
        }

        let far = (origin - self.center).length() + self.radius;
        let margin = MARGIN_CELLS * self.cell + far * STRAY * self.stretch;
        let inverse = direction.recip();
        let crossed = |&index: &usize| {
            let (min, max) = self.boxes[index];

            crosses(origin, direction, inverse, min - margin, max + margin)
        };

        let light = self
            .lights
            .iter()
            .find(|light| light.direction() == direction);

        if let Some(light) = light
            && margin <= light.margin()
        {
            let placements = light.placements(origin).iter();

            reached.extend(placements.map(|&index| index as usize).filter(crossed));

            return;
        }

        let mut stack = [0u32; DEPTH];
        let mut depth = 1;

        while depth > 0 {
            depth -= 1;

            let index = stack[depth] as usize;
            let node = &self.nodes[index];

            if !crosses(
                origin,
                direction,
                inverse,
                node.min - margin,
                node.max + margin,
            ) {
                continue;
            }

            if node.count > 0 {
                let range = node.start as usize..(node.start + node.count) as usize;
                let leaves = self.leaves[range].iter().map(|&leaf| leaf as usize);

                reached.extend(leaves.filter(crossed));
            } else {
                stack[depth] = index as u32 + 1;
                stack[depth + 1] = node.start;
                depth += 2;
            }
        }

        reached.sort_unstable();
    }

    /// Builds the subtree at `depth` over `order`, whose first placement sits
    /// at `offset` in the leaves.
    fn build(
        &mut self,
        boxes: &[(TyVector3F64, TyVector3F64)],
        order: &mut [u32],
        offset: usize,
        depth: usize,
    ) {
        let (min, max) = order.iter().fold(
            (TyVector3F64::INFINITY, TyVector3F64::NEG_INFINITY),
            |(low, high), &index| {
                let (min, max) = boxes[index as usize];

                (low.min(min), high.max(max))
            },
        );

        let index = self.nodes.len();

        self.nodes.push(Node {
            min,
            max,
            start: offset as u32,
            count: order.len() as u32,
        });

        if order.len() <= LEAF {
            return;
        }

        let center = |index: u32| {
            let (min, max) = boxes[index as usize];

            min + max
        };

        let (low, high) = order.iter().fold(
            (TyVector3F64::INFINITY, TyVector3F64::NEG_INFINITY),
            |(low, high), &index| (low.min(center(index)), high.max(center(index))),
        );

        let spread = high - low;
        let bin = |index: u32, axis: usize| {
            let share = (center(index)[axis] - low[axis]) / spread[axis];

            ((share * BINS as f64) as usize).min(BINS - 1)
        };

        // The cheapest split between bins along any axis. A side costs its
        // placements times its box's surface area.
        let best = (0..3)
            .filter(|&axis| spread[axis] > 0.0 && depth < SPLIT_DEPTH)
            .flat_map(|axis| {
                let mut bins = [(0usize, TyVector3F64::INFINITY, TyVector3F64::NEG_INFINITY); BINS];

                for &index in order.iter() {
                    let (min, max) = boxes[index as usize];
                    let (count, low, high) = &mut bins[bin(index, axis)];

                    *count += 1;
                    *low = low.min(min);
                    *high = high.max(max);
                }

                let sweep =
                    |bins: &mut dyn Iterator<Item = &(usize, TyVector3F64, TyVector3F64)>| {
                        bins.scan(
                            (0, TyVector3F64::INFINITY, TyVector3F64::NEG_INFINITY),
                            |(count, low, high), &(add, min, max)| {
                                *count += add;
                                *low = low.min(min);
                                *high = high.max(max);

                                Some(*count as f64 * area(*low, *high))
                            },
                        )
                        .collect::<Vec<f64>>()
                    };

                let left = sweep(&mut bins.iter());
                let right = sweep(&mut bins.iter().rev());

                (1..BINS).map(move |split| (left[split - 1] + right[BINS - 1 - split], axis, split))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));

        let half = best
            .map(|(_, axis, split)| {
                let mut half = 0;

                for at in 0..order.len() {
                    if bin(order[at], axis) < split {
                        order.swap(at, half);
                        half += 1;
                    }
                }

                half
            })
            .filter(|&half| half > 0 && half < order.len())
            .unwrap_or_else(|| {
                let axis =
                    (1..3).fold(0, |axis, a| if spread[a] > spread[axis] { a } else { axis });
                let half = order.len() / 2;

                order.select_nth_unstable_by(half, |&a, &b| {
                    center(a)[axis].total_cmp(&center(b)[axis])
                });

                half
            });

        let (first, second) = order.split_at_mut(half);

        self.build(boxes, first, offset, depth + 1);

        let second_node = self.nodes.len();

        self.build(boxes, second, offset + half, depth + 1);

        self.nodes[index].start = second_node as u32;
        self.nodes[index].count = 0;
    }
}

/// Whether the ray from `origin` along `direction` meets the box from `min`
/// to `max` at or past its origin. `inverse` holds the direction's
/// reciprocal. A direction that is not a number meets every box.
fn crosses(
    origin: TyVector3F64,
    direction: TyVector3F64,
    inverse: TyVector3F64,
    min: TyVector3F64,
    max: TyVector3F64,
) -> bool {
    let mut near: f64 = 0.0;
    let mut far = f64::INFINITY;

    for a in 0..3 {
        if direction[a] == 0.0 {
            if origin[a] < min[a] || origin[a] > max[a] {
                return false;
            }

            continue;
        }

        let to_min = (min[a] - origin[a]) * inverse[a];
        let to_max = (max[a] - origin[a]) * inverse[a];

        near = near.max(to_min.min(to_max));
        far = far.min(to_min.max(to_max));

        if near > far {
            return false;
        }
    }

    true
}

/// Whether every point of the box from `min` to `max`, widened by
/// `cull`'s margin, and every light's position quantize into each
/// placement's grid.
fn within_range(
    scene: &RenderScene,
    cull: &PlacementCull,
    min: TyVector3F64,
    max: TyVector3F64,
) -> bool {
    let margin = MARGIN_CELLS * cull.cell + 2.0 * cull.radius * STRAY * cull.stretch;
    let min = min - margin;
    let max = max + margin;

    let corners = (0..8).map(|corner| {
        TyVector3F64::from_array(array::from_fn(|a| {
            if corner & (1 << a) == 0 {
                min[a]
            } else {
                max[a]
            }
        }))
    });

    let lights = scene
        .iter_lights()
        .filter_map(|(_, light)| match light.shadow_target() {
            Some(ShadowTarget::Position(position)) => Some(position),

            _ => None,
        });

    let points: Vec<TyVector3F64> = corners.chain(lights).collect();

    scene.iter_placements().all(|(_, placement)| {
        let bounds = placement_bounds(scene, placement);

        points
            .iter()
            .all(|&point| quantize_point(grid_point(&placement.transform, point), bounds).is_some())
    })
}

/// The surface area of the box from `min` to `max`.
fn area(min: TyVector3F64, max: TyVector3F64) -> f64 {
    let side = (max - min).max(TyVector3F64::ZERO);

    2.0 * (side.x * side.y + side.y * side.z + side.z * side.x)
}
