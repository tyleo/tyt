use crate::{Lab, Panorama, Srgb, Vector, smoothstep, supersample};
use sky_json::SkyconfigJsonBase;

/// Each face pixel's color in linear light under `base`, for faces
/// `face_width` wide, in the order face, row, column. `panorama` is the
/// base's panorama when it has one.
pub fn render_base(
    base: &SkyconfigJsonBase,
    face_width: usize,
    panorama: Option<&Panorama>,
) -> Vec<[f64; 3]> {
    let mut stops: Vec<(f64, Lab)> = (base.stops.iter())
        .map(|stop| (stop.at, Lab::from_srgb(Srgb::parse(&stop.color))))
        .collect();
    stops.sort_by(|a, b| a.0.total_cmp(&b.0));

    let haze = Srgb::parse(&base.haze.color).to_linear();
    let cap = base.panorama.as_ref().map(|panorama| panorama.cap);

    let shade = |direction: Vector| {
        let elevation = direction.elevation();
        let sky = gradient(&stops, elevation);

        let color = match (panorama, cap) {
            (Some(panorama), Some(cap)) => {
                let image = panorama.color(direction);
                let t = smoothstep(cap, cap + 6.0, elevation);

                [0, 1, 2].map(|at| image[at] + (sky[at] - image[at]) * t)
            }

            _ => {
                let falloff = if elevation >= 0.0 {
                    libm::exp(-elevation / base.haze.height)
                } else {
                    libm::exp(elevation / (base.haze.height * 0.5))
                };
                let t = base.haze.strength * falloff;

                [0, 1, 2].map(|at| sky[at] + (haze[at] - sky[at]) * t)
            }
        };

        [color[0], color[1], color[2], 1.0]
    };

    (supersample(face_width, shade).into_iter())
        .map(|[r, g, b, _]| [r, g, b])
        .collect()
}

/// The color in linear light at `elevation` degrees, blended in OKLab
/// between the stops around it.
fn gradient(stops: &[(f64, Lab)], elevation: f64) -> [f64; 3] {
    let first = stops[0];
    let last = stops[stops.len() - 1];

    let lab = if elevation <= first.0 {
        first.1
    } else if elevation > last.0 {
        last.1
    } else {
        let at = (stops.windows(2))
            .position(|pair| elevation <= pair[1].0)
            .expect("an elevation within the stops falls between two of them");
        let [(low, low_lab), (high, high_lab)] = [stops[at], stops[at + 1]];

        low_lab.mix(high_lab, (elevation - low) / (high - low).max(1e-4))
    };

    lab.to_linear().map(|part| part.max(0.0))
}
