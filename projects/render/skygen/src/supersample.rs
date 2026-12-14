use crate::{SAMPLES, SkyGrid, Vector};

/// The average of `shade` over the directions each pixel of `grid` covers.
/// `shade` gives a color or a cloud's shading terms, then a coverage. The terms average weighted by coverage, and the coverage
/// averages unweighted.
pub fn supersample(grid: &SkyGrid, shade: impl Fn(Vector) -> [f64; 4]) -> Vec<[f64; 4]> {
    let across = (grid.width * SAMPLES) as f64;
    let down = (grid.height * SAMPLES) as f64;
    let mut out = Vec::with_capacity(grid.pixels());

    for image in 0..grid.images {
        for row in 0..grid.height {
            for column in 0..grid.width {
                let mut sum = [0.0; 4];

                for sample_y in 0..SAMPLES {
                    let y = ((row * SAMPLES + sample_y) as f64 + 0.5) / down;

                    for sample_x in 0..SAMPLES {
                        let x = ((column * SAMPLES + sample_x) as f64 + 0.5) / across;
                        let [a, b, c, coverage] = shade(grid.direction(image, x, y));
                        sum = [
                            sum[0] + a * coverage,
                            sum[1] + b * coverage,
                            sum[2] + c * coverage,
                            sum[3] + coverage,
                        ];
                    }
                }

                let pixel = if sum[3] > 0.0 {
                    [sum[0] / sum[3], sum[1] / sum[3], sum[2] / sum[3], sum[3]]
                } else {
                    [0.0; 4]
                };

                out.push([
                    pixel[0],
                    pixel[1],
                    pixel[2],
                    pixel[3] / (SAMPLES * SAMPLES) as f64,
                ]);
            }
        }
    }

    out
}
