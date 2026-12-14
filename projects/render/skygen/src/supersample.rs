use crate::{SAMPLES, Vector, face_direction};

/// Each face pixel's average of `shade` over the directions it covers, for
/// faces `face_width` wide, in the order face, row, column. `shade` gives a
/// color or a cloud's shading terms, then a coverage. The terms average
/// weighted by coverage, and the coverage averages unweighted.
pub fn supersample(face_width: usize, shade: impl Fn(Vector) -> [f64; 4]) -> Vec<[f64; 4]> {
    let across = (face_width * SAMPLES) as f64;
    let mut out = Vec::with_capacity(6 * face_width * face_width);

    for face in 0..6 {
        for row in 0..face_width {
            for column in 0..face_width {
                let mut sum = [0.0; 4];

                for sample_y in 0..SAMPLES {
                    let y = ((row * SAMPLES + sample_y) as f64 + 0.5) / across;

                    for sample_x in 0..SAMPLES {
                        let x = ((column * SAMPLES + sample_x) as f64 + 0.5) / across;
                        let [a, b, c, coverage] = shade(face_direction(face, x, y));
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
