use ty_math::TyVector3F64;

/// The cells along each side of the grid.
const SIDE: usize = 64;

/// How far in meters each box's shadow on the grid reaches past its corners,
/// so rounding never drops a box.
const SLACK: f64 = 1e-6;

/// A grid across the beam of a directional light. Each cell lists the
/// placements whose widened boxes shade it as seen along the light. A ray
/// along the light stays on one spot of the grid, so it can only cross the
/// boxes its start's cell lists.
pub struct LightCull {
    direction: TyVector3F64,

    /// Two unit axes across the beam.
    axes: [TyVector3F64; 2],

    /// The grid's min corner on each axis across the beam.
    min: [f64; 2],

    /// The cells per meter on each axis across the beam.
    density: [f64; 2],

    /// The margin `new` widened each box by.
    margin: f64,

    /// Where each cell's placements start in `indices`, then where the last
    /// cell's end.
    starts: Vec<u32>,

    /// Each cell's placements in turn, ascending.
    indices: Vec<u32>,
}

impl LightCull {
    /// The grid for a light along the unit `direction` over `boxes`, each
    /// widened by `margin`.
    pub fn new(
        direction: TyVector3F64,
        boxes: &[(TyVector3F64, TyVector3F64)],
        margin: f64,
    ) -> Self {
        let side = if direction.x.abs() < 0.9 {
            TyVector3F64::X
        } else {
            TyVector3F64::Y
        };

        let first = direction.cross(side).normalize();
        let axes = [first, direction.cross(first)];

        // Each box's shadow on the grid, as its min and max on each axis.
        let shadows: Vec<[[f64; 2]; 2]> = boxes
            .iter()
            .map(|&(min, max)| {
                let (min, max) = (min - margin, max + margin);

                axes.map(|axis| {
                    (0..8).fold([f64::INFINITY, f64::NEG_INFINITY], |[low, high], corner| {
                        let at = TyVector3F64::new(
                            if corner & 1 == 0 { min.x } else { max.x },
                            if corner & 2 == 0 { min.y } else { max.y },
                            if corner & 4 == 0 { min.z } else { max.z },
                        );
                        let along = at.dot(axis);

                        [low.min(along - SLACK), high.max(along + SLACK)]
                    })
                })
            })
            .collect();

        let bounds = |a: usize| {
            shadows
                .iter()
                .fold([f64::INFINITY, f64::NEG_INFINITY], |[low, high], shadow| {
                    [low.min(shadow[a][0]), high.max(shadow[a][1])]
                })
        };

        let extents = [bounds(0), bounds(1)];
        let min = extents.map(|[low, _]| low);
        let density = extents.map(|[low, high]| SIDE as f64 / (high - low).max(SLACK));

        let mut cull = LightCull {
            direction,
            axes,
            min,
            density,
            margin,
            starts: vec![0; SIDE * SIDE + 1],
            indices: Vec::new(),
        };

        // Count each cell's placements, then lay them out in turn.
        let cells = |shadow: &[[f64; 2]; 2]| {
            let [us, vs] = [0, 1].map(|a| {
                let [low, high] = shadow[a].map(|along| cull.cell(a, along));

                low..=high
            });

            us.flat_map(move |u| vs.clone().map(move |v| u * SIDE + v))
        };

        let mut counts = vec![0u32; SIDE * SIDE];

        for shadow in &shadows {
            for cell in cells(shadow) {
                counts[cell] += 1;
            }
        }

        let mut starts = Vec::with_capacity(SIDE * SIDE + 1);
        let mut total = 0;

        starts.push(0);

        for count in &counts {
            total += count;
            starts.push(total);
        }

        let mut indices = vec![0u32; total as usize];
        let mut next: Vec<u32> = starts[..SIDE * SIDE].to_vec();

        for (index, shadow) in shadows.iter().enumerate() {
            for cell in cells(shadow) {
                indices[next[cell] as usize] = index as u32;
                next[cell] += 1;
            }
        }

        cull.starts = starts;
        cull.indices = indices;
        cull
    }

    /// The light's direction.
    pub fn direction(&self) -> TyVector3F64 {
        self.direction
    }

    /// The margin `new` widened each box by.
    pub fn margin(&self) -> f64 {
        self.margin
    }

    /// The placements, ascending, whose widened boxes a ray along the light
    /// from `origin` can cross.
    pub fn placements(&self, origin: TyVector3F64) -> &[u32] {
        let spot = self.axes.map(|axis| origin.dot(axis));

        let inside = (0..2).all(|a| {
            let cell = (spot[a] - self.min[a]) * self.density[a];

            (0.0..SIDE as f64).contains(&cell)
        });

        if !inside {
            return &[];
        }

        let cell = self.cell(0, spot[0]) * SIDE + self.cell(1, spot[1]);

        &self.indices[self.starts[cell] as usize..self.starts[cell + 1] as usize]
    }

    /// The cell on axis `a` across the beam that holds `along`, clamped to
    /// the grid.
    fn cell(&self, a: usize, along: f64) -> usize {
        let cell = ((along - self.min[a]) * self.density[a]).floor();

        cell.clamp(0.0, (SIDE - 1) as f64) as usize
    }
}
