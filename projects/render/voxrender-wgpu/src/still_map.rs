use crate::PlacedBox;
use ty_math::TyVector3F64;

/// The meters that cover a ray's drift across the light within the scene
/// and the error of a point's place along it.
const MARGIN: f64 = 0.01;

/// The least side of a texel in meters.
const LEAST_SIDE: f64 = 0.01;

/// The most texels along each of the map's sides.
const MOST_TEXELS: f64 = 512.0;

/// A map across a light of where the still placements' cells lie along it.
/// A point past every cell in its column takes no shadow from them. A point
/// under a solid box that covers its whole texel lies in the box's shadow.
pub struct StillMap {
    /// The cells of its object that a cell of a box in the map spans.
    pub size: u32,

    /// Two unit axes across the light, then the unit direction toward it.
    pub axes: [TyVector3F64; 3],

    /// The map's low corner along the first two axes, in meters.
    pub low: [f64; 2],

    /// The side of a texel in meters.
    pub side: f64,

    pub width: u32,

    pub height: u32,

    /// Two words for each texel, row by row, as `f32` bits along the light:
    /// the farthest a still cell can reach over the texel, then the least
    /// over the texel that a solid box covering it reaches. Negative
    /// infinity where none does.
    pub words: Vec<u32>,
}

impl StillMap {
    /// The map under a light along the unit `toward` of the cells of
    /// `marched` and `solid` that span `size` of their objects' cells.
    pub fn new(
        toward: TyVector3F64,
        marched: &[PlacedBox],
        solid: &[PlacedBox],
        size: u32,
    ) -> Self {
        let across = toward
            .cross(if toward.x.abs() < 0.5 {
                TyVector3F64::X
            } else {
                TyVector3F64::Y
            })
            .normalize();
        let axes = [across, toward.cross(across), toward];

        let mut boxes = Vec::new();

        for (list, solid) in [(marched, false), (solid, true)] {
            for placed in list.iter().filter(|placed| placed.span == size) {
                boxes.push((Oriented::new(placed, axes), solid));
            }
        }

        let mut least = [f64::INFINITY; 2];
        let mut most = [f64::NEG_INFINITY; 2];

        for (box_, _) in &boxes {
            for axis in 0..2 {
                least[axis] = least[axis].min(box_.least[axis]);
                most[axis] = most[axis].max(box_.most[axis]);
            }
        }

        if boxes.is_empty() {
            return StillMap {
                size,
                axes,
                low: [0.0; 2],
                side: LEAST_SIDE,
                width: 0,
                height: 0,
                words: Vec::new(),
            };
        }

        let reach = MARGIN + LEAST_SIDE;
        let low = least.map(|value| value - reach);
        let extent = [0, 1].map(|axis| most[axis] + reach - low[axis]);
        let side = (extent[0].max(extent[1]) / MOST_TEXELS).max(LEAST_SIDE);
        let [width, height] = extent.map(|extent| (extent / side).ceil() as u32);

        let mut texels = Texels {
            low,
            side,
            width,
            height,
            top: vec![f64::NEG_INFINITY; (width * height) as usize],
            under: vec![f64::NEG_INFINITY; (width * height) as usize],
        };

        for (box_, solid) in &boxes {
            texels.add(box_, *solid);
        }

        let words = (texels.top.iter().zip(&texels.under))
            .flat_map(|(&top, &under)| [(top as f32).to_bits(), (under as f32).to_bits()])
            .collect();

        StillMap {
            size,
            axes,
            low,
            side,
            width,
            height,
            words,
        }
    }
}

/// A map's texels as they fill.
struct Texels {
    low: [f64; 2],

    side: f64,

    width: u32,

    height: u32,

    top: Vec<f64>,

    under: Vec<f64>,
}

impl Texels {
    /// Adds `box_`'s cells to the texels it reaches. A solid box also
    /// shadows the texels it covers. A texel takes in what lies within
    /// [`MARGIN`] of it.
    fn add(&mut self, box_: &Oriented, solid: bool) {
        let texel = |value: f64, axis: usize| ((value - self.low[axis]) / self.side).floor() as i64;

        let radius = self.side / 2.0 + MARGIN;
        let rows = texel(box_.least[1] - MARGIN, 1).max(0)
            ..=texel(box_.most[1] + MARGIN, 1).min(i64::from(self.height) - 1);

        for row in rows {
            let columns = texel(box_.least[0] - MARGIN, 0).max(0)
                ..=texel(box_.most[0] + MARGIN, 0).min(i64::from(self.width) - 1);

            for column in columns {
                let center = [column, row].map(|at| (at as f64 + 0.5) * self.side);
                let center = [center[0] + self.low[0], center[1] + self.low[1]];
                let at = (row * i64::from(self.width) + column) as usize;

                self.top[at] = self.top[at].max(box_.top_over(center, radius));

                if !solid {
                    continue;
                }

                let ends = [[-1.0, -1.0], [1.0, -1.0], [-1.0, 1.0], [1.0, 1.0]]
                    .map(|[x, y]| box_.end_at([center[0] + x * radius, center[1] + y * radius]));

                // The ends are the least at the square's corners because
                // the box is convex.
                if let [Some(a), Some(b), Some(c), Some(d)] = ends {
                    self.under[at] = self.under[at].max(a.min(b).min(c).min(d));
                }
            }
        }
    }
}

/// A box along a light's axes.
struct Oriented {
    /// The box's center, its axes, and its half extent along each.
    center: TyVector3F64,
    axes: [TyVector3F64; 3],
    halves: TyVector3F64,

    /// The low and high corners across the light of the rectangle around
    /// the box.
    least: [f64; 2],
    most: [f64; 2],

    /// The farthest the box reaches toward the light.
    farthest: f64,
}

impl Oriented {
    fn new(placed: &PlacedBox, light: [TyVector3F64; 3]) -> Self {
        let along =
            |vector: TyVector3F64| TyVector3F64::from_array(light.map(|axis| axis.dot(vector)));

        let (center, axes, halves) = placed.oriented();
        let center = along(center);
        let axes = axes.map(along);

        let reach = [0, 1, 2].map(|at| {
            (0..3)
                .map(|box_axis| axes[box_axis][at].abs() * halves[box_axis])
                .sum::<f64>()
        });

        Oriented {
            center,
            axes,
            halves,
            least: [center.x - reach[0], center.y - reach[1]],
            most: [center.x + reach[0], center.y + reach[1]],
            farthest: center.z + reach[2],
        }
    }

    /// No less than the farthest the box reaches toward the light over the
    /// square of half side `radius` around `center` across it.
    fn top_over(&self, center: [f64; 2], radius: f64) -> f64 {
        let mut top = self.farthest;

        for at in 0..3 {
            let axis = self.axes[at];

            if axis.z.abs() < 1.0e-9 {
                continue;
            }

            // The face whose normal turns toward the light bounds the box
            // along it.
            let face = axis.dot(self.center) + self.halves[at] * axis.z.signum();
            let middle = (face - axis.x * center[0] - axis.y * center[1]) / axis.z;
            let slope = (axis.x.abs() + axis.y.abs()) / axis.z.abs();

            top = top.min(middle + slope * radius);
        }

        top
    }

    /// How far toward the light the line along it through `point` across
    /// it leaves the box, or `None` where it misses the box.
    fn end_at(&self, point: [f64; 2]) -> Option<f64> {
        let mut start = f64::NEG_INFINITY;
        let mut end = f64::INFINITY;

        for at in 0..3 {
            let axis = self.axes[at];
            let half = self.halves[at];
            let offset = axis.x * (point[0] - self.center.x) + axis.y * (point[1] - self.center.y)
                - axis.z * self.center.z;

            if axis.z.abs() < 1.0e-12 {
                if offset.abs() >= half {
                    return None;
                }

                continue;
            }

            let [a, b] = [-half, half].map(|bound| (bound - offset) / axis.z);

            start = start.max(a.min(b));
            end = end.min(a.max(b));
        }

        (start < end).then_some(end)
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        PlacedBox, StillMap, TileScene, ViewLights, fixtures::moving_cubes, still_map::MARGIN,
    };
    use ty_math::TyVector3F64;

    /// What a still map tells of a point's light.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum StillLight {
        /// No still cell lies toward the light from the point.
        Lit,

        /// A still solid box lies toward the light from the point.
        Dark,

        /// The map cannot tell.
        Unknown,
    }

    /// What `map` tells of the light at `point` in the world, as
    /// `lit_fill.wgsl`'s `still_light` reads it.
    fn light_at(map: &StillMap, point: TyVector3F64) -> StillLight {
        let [u, v, w] = map.axes.map(|axis| axis.dot(point));
        let column = [(u - map.low[0]) / map.side, (v - map.low[1]) / map.side];

        if column[0] < 0.0
            || column[1] < 0.0
            || column[0] >= f64::from(map.width)
            || column[1] >= f64::from(map.height)
        {
            return StillLight::Lit;
        }

        let at = 2 * (column[1] as usize * map.width as usize + column[0] as usize);
        let [top, under] = [at, at + 1].map(|word| f64::from(f32::from_bits(map.words[word])));

        if w < under - MARGIN {
            StillLight::Dark
        } else if w > top + MARGIN {
            StillLight::Lit
        } else {
            StillLight::Unknown
        }
    }

    /// Whether the ray from `point` along the unit `toward` meets `placed`.
    fn meets(placed: &PlacedBox, point: TyVector3F64, toward: TyVector3F64) -> bool {
        let (center, axes, halves) = placed.oriented();
        let mut start = 0.0f64;
        let mut end = f64::INFINITY;

        for at in 0..3 {
            let offset = axes[at].dot(point - center);
            let rate = axes[at].dot(toward);

            if rate.abs() < 1.0e-12 {
                if offset.abs() > halves[at] {
                    return false;
                }

                continue;
            }

            let [a, b] = [-halves[at], halves[at]].map(|bound| (bound - offset) / rate);

            start = start.max(a.min(b));
            end = end.min(a.max(b));
        }

        start <= end
    }

    #[test]
    fn a_still_maps_lit_and_dark_points_match_the_rays_toward_its_light() {
        let (scene, motion) = moving_cubes(false);
        let mut tiles = TileScene::of(&scene, true, false).unwrap();

        motion.mark(&mut tiles);

        let still = |placed: &PlacedBox| !tiles.movers.contains(&placed.placement.to_usize_id());
        let marched: Vec<_> = PlacedBox::list(&tiles, |object| &object.masks.boxes)
            .into_iter()
            .filter(still)
            .collect();
        let solid: Vec<_> = PlacedBox::list(&tiles, |object| &object.masks.solids)
            .into_iter()
            .filter(still)
            .collect();

        let toward = ViewLights::new(&tiles.lights).unwrap().shadow.unwrap();
        let map = StillMap::new(toward, &marched, &solid, 1);

        let mut seed = 11u64;

        let mut next = || {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);

            (seed >> 11) as f64 / (1u64 << 53) as f64
        };

        let mut counts = [0; 3];

        for _ in 0..20_000 {
            let point = TyVector3F64::new(next() * 3.2 - 0.1, next() * 1.6, next() * 3.2 - 0.1);
            let kept = |placed: &&PlacedBox| placed.span == 1;

            match light_at(&map, point) {
                StillLight::Lit => {
                    counts[0] += 1;

                    let boxes = marched.iter().chain(&solid);

                    assert!(
                        !boxes
                            .filter(kept)
                            .any(|placed| meets(placed, point, toward))
                    );
                }

                StillLight::Dark => {
                    counts[1] += 1;

                    assert!(
                        solid
                            .iter()
                            .filter(kept)
                            .any(|placed| meets(placed, point, toward))
                    );
                }

                StillLight::Unknown => counts[2] += 1,
            }
        }

        assert!(counts.iter().all(|&count| count > 1000), "{counts:?}");
    }
}
