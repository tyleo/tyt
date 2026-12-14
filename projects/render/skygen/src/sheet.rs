use crate::{Vector, fbm, smoothstep};

/// A sheet layer's settings, as the recipe gives them.
#[derive(Clone, Debug)]
pub struct Sheet {
    /// How much of the sky the sheet covers.
    pub cover: f64,

    /// How soft its edges are.
    pub softness: f64,

    /// How far its shapes swirl.
    pub billow: f64,

    /// The octaves of noise.
    pub detail: u32,

    /// The scale of its shapes.
    pub size: f64,

    /// How much its thick parts darken.
    pub dark: f64,

    /// The elevation in degrees above which it stands clear of the haze.
    pub haze: f64,

    /// The noise's seed.
    pub seed: u32,
}

impl Sheet {
    /// The shading terms along `direction` under light from `light`: how
    /// lit, how clear of the haze, how much rim, and the coverage.
    pub fn shade(&self, direction: Vector, light: Vector) -> [f64; 4] {
        if direction.y <= 0.003 {
            return [0.0; 4];
        }

        let elevation = direction.elevation();
        let scale = 0.6 / self.size / direction.y.max(0.01);
        let seed = f64::from(self.seed);
        let p = [
            direction.x * scale + seed * 17.13,
            direction.z * scale + seed * 31.71,
        ];
        let warp = [
            fbm(p, self.detail),
            fbm([p[0] + 5.2, p[1] + 1.3], self.detail),
        ];
        let warped = [p[0] + self.billow * warp[0], p[1] + self.billow * warp[1]];
        let noise = fbm(warped, self.detail);
        let threshold = 0.47 + (0.5 - self.cover) * 0.5;
        let density = smoothstep(threshold - self.softness, threshold + self.softness, noise);
        let coverage = density * smoothstep(1.0, self.haze, elevation);

        if coverage <= 0.0 {
            return [0.0; 4];
        }

        // The noise a step toward the light, which shades the side facing it.
        let toward = libm::hypot(light.x + 1e-5, light.z);
        let step = [(light.x + 1e-5) / toward, light.z / toward];
        let ahead = fbm(
            [warped[0] + step[0] * 0.12, warped[1] + step[1] * 0.12],
            self.detail,
        );
        let below = if light.y < 0.0 { 0.5 } else { 1.0 };
        let lit = (0.55 + (noise - ahead) * 6.0).clamp(0.0, 1.0) * below;
        let core = smoothstep(threshold, threshold + 0.25, noise);
        let rim = libm::pow(direction.dot(light).max(0.0), 48.0)
            * (1.0 - smoothstep(threshold, threshold + 0.05, noise));

        [
            lit * (1.0 - self.dark * core),
            smoothstep(0.0, self.haze * 2.5, elevation),
            rim.clamp(0.0, 1.0),
            coverage,
        ]
    }
}
