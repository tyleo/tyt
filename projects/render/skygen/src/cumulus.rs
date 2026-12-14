use crate::{CumulusPlacement, Mulberry32, Vector, hash, smoothstep};
use std::f64::consts::PI;

/// Clouds floating over the horizon. Each cloud is a row of puffs over a
/// flat base, in a frame at its base's direction.
#[derive(Clone, Debug)]
pub struct Cumulus {
    /// The clouds, highest first.
    clouds: Vec<Cloud>,

    /// How much the clouds' bases darken.
    dark: f64,

    /// The elevation in degrees above which the clouds stand clear of the
    /// haze.
    haze: f64,
}

/// One cloud.
#[derive(Clone, Debug)]
struct Cloud {
    /// The elevation of its base in radians.
    elevation: f64,

    /// The direction of its base.
    center: Vector,

    /// Its frame's right and up, across the sky from its base.
    right: Vector,

    up: Vector,

    /// Its half width as a tangent.
    width: f64,

    /// Its height over its half width.
    height: f64,

    /// Its puffs from left to right.
    puffs: Vec<Puff>,
}

/// A ball over a column down to its cloud's base, in the cloud's frame.
#[derive(Clone, Debug)]
struct Puff {
    x: f64,

    y: f64,

    radius: f64,
}

impl Cumulus {
    /// The clouds `placement` scatters, more of them toward the horizon and
    /// each smaller the lower it lies.
    pub fn place(placement: &CumulusPlacement) -> Self {
        let mut random = Mulberry32::new(placement.seed.wrapping_mul(7919).wrapping_add(17));
        let mut clouds = Vec::with_capacity(placement.count as usize);

        for _ in 0..placement.count {
            let (mut azimuth, mut elevation, mut half) = (0.0, 0.0, 0.0);

            for _ in 0..20 {
                azimuth = random.next_f64() * 2.0 * PI;
                elevation = (placement.lowest
                    + (placement.highest - placement.lowest) * libm::pow(random.next_f64(), 1.6))
                .to_radians();
                half = (placement.size
                    * (2.5 + 13.0 * libm::sin(elevation))
                    * (0.7 + 0.6 * random.next_f64()))
                .to_radians();

                let center = Vector::from_angles(azimuth, elevation);
                let clear = (placement.clear_of.iter()).all(|&(sprite, keep)| {
                    libm::acos(center.dot(sprite).clamp(-1.0, 1.0)) > half * 1.6 + keep
                });

                if clear {
                    break;
                }
            }

            let center = Vector::from_angles(azimuth, elevation);
            let right = center.cross(Vector::new(0.0, 1.0, 0.0)).normalized();
            let height = 0.35 + 0.35 * random.next_f64();
            let seed = (random.next_f64() * 1000.0).floor();
            let puff_count = 4 + (random.next_f64() * 4.0).floor() as usize;

            let puffs = (0..puff_count)
                .map(|at| {
                    let at_f = at as f64;
                    let along = at_f / (puff_count - 1) as f64;
                    let x = -0.7 + 1.4 * along + (hash([seed, at_f]) - 0.5) * 0.25;
                    let middle = 1.0 - x.abs();
                    let radius = (0.22 + 0.2 * hash([seed + 3.1, at_f])) * (0.7 + 0.6 * middle);
                    let y = height * (0.25 + 0.75 * middle * hash([seed + 7.7, at_f]));

                    Puff { x, y, radius }
                })
                .collect();

            clouds.push(Cloud {
                elevation,
                center,
                right,
                up: right.cross(center),
                width: libm::tan(half),
                height,
                puffs,
            });
        }

        clouds.sort_by(|a, b| b.elevation.total_cmp(&a.elevation));

        Self {
            clouds,
            dark: placement.dark,
            haze: placement.haze,
        }
    }

    /// The shading terms along `direction` under light from `light`: how
    /// lit, how clear of the haze, how much rim, and the coverage.
    pub fn shade(&self, direction: Vector, light: Vector) -> [f64; 4] {
        for cloud in &self.clouds {
            let t = direction.dot(cloud.center);

            if t < 0.6 {
                continue;
            }

            let x = direction.dot(cloud.right) / t / cloud.width;
            let y = direction.dot(cloud.up) / t / cloud.width;

            if x.abs() > 1.25 || y < 0.0 || y > 2.0 * cloud.height + 0.7 {
                continue;
            }

            // A point takes the lowest puff it lies in because that puff
            // stands in front. The column under the puffs faces a little down.
            let mut top = -1.0_f64;
            let mut front = f64::INFINITY;
            let mut normal = Vector::new(0.0, -0.35, 1.0).normalized();

            for puff in &cloud.puffs {
                let (dx, dy) = (x - puff.x, y - puff.y);

                if dx.abs() > puff.radius {
                    continue;
                }

                top = top.max(puff.y + (puff.radius * puff.radius - dx * dx).sqrt());

                if dx * dx + dy * dy <= puff.radius * puff.radius && puff.y < front {
                    front = puff.y;
                    let (nx, ny) = (dx / puff.radius, dy / puff.radius);
                    normal = Vector::new(nx, ny, (1.0 - nx * nx - ny * ny).max(0.0).sqrt());
                }
            }

            if y > top {
                continue;
            }

            // The light in the cloud's frame, with +Z toward the eye. A
            // backlit cloud darkens only partway. Its outline catches a silver
            // lining.
            let toward = Vector::new(
                light.dot(cloud.right),
                light.dot(cloud.up) + 0.25,
                -0.5 * light.dot(cloud.center),
            )
            .normalized();
            let base = 1.0 - self.dark + self.dark * smoothstep(0.0, 0.2 * top.max(1e-3), y);
            let shade = (0.25 + 0.75 * (0.5 + 0.5 * normal.dot(toward))) * base;
            let back = light.dot(cloud.center).max(0.0);
            let edge = smoothstep(0.45, 0.85, 1.0 - normal.z);
            let rim = libm::pow(direction.dot(light).max(0.0), 24.0).max(back * back) * edge;

            return [
                shade.clamp(0.0, 1.0),
                smoothstep(0.0, self.haze * 2.5, direction.elevation()),
                rim.clamp(0.0, 1.0),
                1.0,
            ];
        }

        [0.0; 4]
    }
}
