use crate::{Lab, Mulberry32, SkyGrid, Srgb, star_hash};
use sky_json::{SkyconfigJsonLayer, SkyconfigJsonPalette, SkyconfigJsonSky};
use std::collections::BTreeMap;

/// A 4 by 4 Bayer matrix, the thresholds dithering steps through.
const BAYER: [f64; 16] = [
    0.0, 8.0, 2.0, 10.0, 12.0, 4.0, 14.0, 6.0, 3.0, 11.0, 1.0, 9.0, 15.0, 7.0, 13.0, 5.0,
];

/// The palette `sky` takes and the palette index of each pixel of `grid`.
///
/// 1. `base`: each pixel's color in linear light
/// 2. `layers`: the sky's layers in drawing order, each cloud layer with its
///    supersampled shading terms
/// 3. `haze`: the color clouds fade toward
///
/// A cloud pixel takes one of a few flat tones between its layer's shadow
/// and lit colors, then one of three steps toward `haze`. Flat tones keep
/// clouds from reading as noise.
pub fn pixelate(
    grid: &SkyGrid,
    base: &[[f64; 3]],
    layers: &[(&SkyconfigJsonLayer, Option<Vec<[f64; 4]>>)],
    sky: &SkyconfigJsonSky,
    haze: Lab,
) -> (Vec<[u8; 3]>, Vec<usize>) {
    let pixels = grid.pixels();
    let (width, height) = (grid.width, grid.height);
    let colors: Vec<Lab> = base.iter().map(|&color| Lab::from_linear(color)).collect();
    let light = Lab::from_srgb(Srgb::parse(&sky.light.color));
    let lab = |hex: &str| Lab::from_srgb(Srgb::parse(hex));

    let mut tones: Vec<Lab> = Vec::new();
    let mut tone_ids: Vec<Option<Vec<Option<usize>>>> = Vec::with_capacity(layers.len());

    for (layer, terms) in layers {
        let (count, lit, shadow) = match layer {
            SkyconfigJsonLayer::Sheet {
                tones, lit, shadow, ..
            }
            | SkyconfigJsonLayer::Cumulus {
                tones, lit, shadow, ..
            } => (*tones, lab(lit), lab(shadow)),

            SkyconfigJsonLayer::Stars { .. } => {
                tone_ids.push(None);
                continue;
            }
        };

        let terms = terms.as_ref().expect("a cloud layer carries its shading");
        let mut keys = BTreeMap::new();
        let mut ids = vec![None; pixels];

        for (pixel, &[shade, clear, rim, coverage]) in terms.iter().enumerate() {
            if coverage < 0.5 {
                continue;
            }

            let tone = ((shade * f64::from(count)).floor() as u32).min(count - 1);
            let step = (clear * 2.0).round() as u32;
            let rim = rim > 0.35;

            let id = *keys.entry((tone, step, rim)).or_insert_with(|| {
                let mut color = shadow.mix(lit, f64::from(tone) / f64::from(count - 1));

                if rim {
                    color = color.mix(light, 0.5);
                }

                color = haze.mix(color, 0.35 + 0.65 * f64::from(step) / 2.0);
                tones.push(Lab::from_srgb(color.to_srgb()));
                tones.len() - 1
            });

            ids[pixel] = Some(id);
        }

        tone_ids.push(Some(ids));
    }

    let labs = match &sky.palette {
        SkyconfigJsonPalette::Fixed { colors } => colors.iter().map(|hex| lab(hex)).collect(),

        SkyconfigJsonPalette::Fit { count } => {
            let mut fixed: Vec<Lab> = (layers.iter())
                .filter_map(|(layer, _)| match layer {
                    SkyconfigJsonLayer::Stars { colors, .. } => {
                        Some([lab(&colors[0]), lab(&colors[1])])
                    }
                    _ => None,
                })
                .flatten()
                .collect();
            fixed.extend(&tones);

            let centers = fit(&colors, &fixed, *count);
            fixed.extend(centers);
            fixed
        }
    };

    let bytes: Vec<[u8; 3]> = labs.iter().map(|color| color.to_srgb().0).collect();
    let palette: Vec<Lab> = bytes
        .iter()
        .map(|&color| Lab::from_srgb(Srgb(color)))
        .collect();

    let mut sky_ids = Vec::with_capacity(pixels);

    for image in 0..grid.images {
        for row in 0..height {
            for column in 0..width {
                let pixel = (image * height + row) * width + column;
                sky_ids.push(nearest(&palette, colors[pixel], column, row, sky.dither));
            }
        }
    }

    let mut flat = if sky.strays && sky.dither == 0.0 {
        clean_strays(&sky_ids, grid)
    } else {
        sky_ids
    };

    let tone_palette: Vec<usize> = (tones.iter())
        .map(|&tone| nearest(&palette, tone, 0, 0, 0.0))
        .collect();

    for ((layer, _), ids) in layers.iter().zip(tone_ids) {
        match (layer, ids) {
            (
                SkyconfigJsonLayer::Stars {
                    share,
                    lowest,
                    colors,
                    seed,
                },
                _,
            ) => {
                // Stars land on single pixels. No clean-up runs over them.
                let [first, second] =
                    [0, 1].map(|at| nearest(&palette, lab(&colors[at]), 0, 0, 0.0));
                let lowest = libm::sin(lowest.to_radians());

                for image in 0..grid.images {
                    for row in 0..height {
                        for column in 0..width {
                            let direction = grid.direction(
                                image,
                                (column as f64 + 0.5) / width as f64,
                                (row as f64 + 0.5) / height as f64,
                            );

                            if direction.y < lowest {
                                continue;
                            }

                            let hash = star_hash(image as u32, column as u32, row as u32, *seed);

                            if hash < *share {
                                let pixel = (image * height + row) * width + column;
                                flat[pixel] = if hash < share * 0.4 { first } else { second };
                            }
                        }
                    }
                }
            }

            (_, ids) => {
                let ids = ids.expect("a cloud layer carries its tones");
                let mut ids: Vec<Option<usize>> = (ids.into_iter())
                    .map(|id| id.map(|id| tone_palette[id]))
                    .collect();
                let smoothing = match layer {
                    SkyconfigJsonLayer::Sheet { smoothing, .. }
                    | SkyconfigJsonLayer::Cumulus { smoothing, .. } => *smoothing,
                    SkyconfigJsonLayer::Stars { .. } => 0,
                };

                for _ in 0..smoothing {
                    ids = majority(&ids, grid);
                }

                if sky.strays {
                    ids = clean_strays(&ids, grid);
                }

                for (pixel, id) in ids.into_iter().enumerate() {
                    if let Some(id) = id {
                        flat[pixel] = id;
                    }
                }
            }
        }
    }

    (bytes, flat)
}

/// The colors, at least four, that a palette of `count` adds around `fixed`
/// to fit `colors`. Seeds go by distance from the colors taken so far, and
/// k-means in OKLab refines them.
fn fit(colors: &[Lab], fixed: &[Lab], count: u32) -> Vec<Lab> {
    let free = (count as usize).saturating_sub(fixed.len()).max(4);
    let stride = (colors.len() / 16000).max(1);
    let points: Vec<Lab> = colors.iter().step_by(stride).copied().collect();
    let mut random = Mulberry32::new(1234);
    let closest = |point: Lab, among: &[Lab]| {
        (among.iter())
            .map(|&color| point.distance_squared(color))
            .fold(f64::INFINITY, f64::min)
    };
    let mut near: Vec<f64> = points.iter().map(|&point| closest(point, fixed)).collect();
    let mut centers: Vec<Lab> = Vec::with_capacity(free);

    for _ in 0..free {
        let sum: f64 = near.iter().map(|distance| distance.min(4.0)).sum();
        let mut pick = random.next_f64() * sum;
        let mut at = 0;

        while at < points.len() - 1 {
            pick -= near[at].min(4.0);

            if pick <= 0.0 {
                break;
            }

            at += 1;
        }

        let center = points[at];
        centers.push(center);

        for (distance, &point) in near.iter_mut().zip(&points) {
            *distance = distance.min(point.distance_squared(center));
        }
    }

    for _ in 0..10 {
        let mut sums = vec![([0.0; 3], 0.0); centers.len()];

        for &point in &points {
            let mut best = closest(point, fixed);
            let mut owner = None;

            for (index, &center) in centers.iter().enumerate() {
                let distance = point.distance_squared(center);

                if distance < best {
                    best = distance;
                    owner = Some(index);
                }
            }

            if let Some(owner) = owner {
                let (sum, count) = &mut sums[owner];
                *sum = [0, 1, 2].map(|at| sum[at] + point.0[at]);
                *count += 1.0;
            }
        }

        for (center, (sum, count)) in centers.iter_mut().zip(sums) {
            if count > 0.0 {
                *center = Lab(sum.map(|part| part / count));
            }
        }
    }

    centers
}

/// The index of the nearest color in `palette` to `color`. Under `dither`,
/// the Bayer threshold at `column` and `row` picks between the two nearest
/// by where `color` lies between them.
fn nearest(palette: &[Lab], color: Lab, column: usize, row: usize, dither: f64) -> usize {
    let (mut best, mut best_at) = (f64::INFINITY, 0);
    let (mut next, mut next_at) = (f64::INFINITY, 0);

    for (at, &entry) in palette.iter().enumerate() {
        let distance = entry.distance_squared(color);

        if distance < best {
            (next, next_at) = (best, best_at);
            (best, best_at) = (distance, at);
        } else if distance < next {
            (next, next_at) = (distance, at);
        }
    }

    if dither == 0.0 || palette.len() < 2 {
        return best_at;
    }

    let (a, b) = (palette[best_at].0, palette[next_at].0);
    let edge = [0, 1, 2].map(|at| b[at] - a[at]);
    let length = edge.iter().map(|part| part * part).sum::<f64>();
    let t = if length > 0.0 {
        ((0..3)
            .map(|at| (color.0[at] - a[at]) * edge[at])
            .sum::<f64>()
            / length)
            .clamp(0.0, 1.0)
    } else {
        0.0
    };
    let threshold = BAYER[(row & 3) * 4 + (column & 3)] / 16.0 + 1.0 / 32.0 - 0.5;

    if t > 0.5 + threshold * dither {
        next_at
    } else {
        best_at
    }
}

/// `ids` with each pixel whose value none of its four neighbors in its
/// image share taking their commonest, the least on a tie.
fn clean_strays<T: Copy + Ord>(ids: &[T], grid: &SkyGrid) -> Vec<T> {
    let mut out = ids.to_vec();
    let (width, height) = (grid.width, grid.height);

    for image in 0..grid.images {
        for row in 0..height {
            for column in 0..width {
                let pixel = (image * height + row) * width + column;
                let value = ids[pixel];
                let mut neighbors = Vec::with_capacity(4);

                if column > 0 {
                    neighbors.push(ids[pixel - 1]);
                }

                if column + 1 < width {
                    neighbors.push(ids[pixel + 1]);
                }

                if row > 0 {
                    neighbors.push(ids[pixel - width]);
                }

                if row + 1 < height {
                    neighbors.push(ids[pixel + width]);
                }

                if neighbors.is_empty() || neighbors.contains(&value) {
                    continue;
                }

                let mut counts = BTreeMap::new();

                for &neighbor in &neighbors {
                    *counts.entry(neighbor).or_insert(0) += 1;
                }

                let most = counts
                    .values()
                    .copied()
                    .max()
                    .expect("a pixel here has neighbors");
                out[pixel] = (counts.into_iter())
                    .find(|&(_, count)| count == most)
                    .expect("the most is some neighbor's count")
                    .0;
            }
        }
    }

    out
}

/// `ids` with each pixel taking the value that holds more than half of its
/// neighborhood of up to 3 by 3 in its image. The pass rounds off ragged
/// edges and fills pinholes.
fn majority<T: Copy + Eq>(ids: &[T], grid: &SkyGrid) -> Vec<T> {
    let mut out = ids.to_vec();
    let mut window = Vec::with_capacity(9);
    let (width, height) = (grid.width, grid.height);

    for image in 0..grid.images {
        for row in 0..height {
            for column in 0..width {
                window.clear();

                for y in row.saturating_sub(1)..=(row + 1).min(height - 1) {
                    for x in column.saturating_sub(1)..=(column + 1).min(width - 1) {
                        window.push(ids[(image * height + y) * width + x]);
                    }
                }

                let pixel = (image * height + row) * width + column;
                let (mut best, mut best_count) = (ids[pixel], 0);

                for &value in &window {
                    let count = window.iter().filter(|&&other| other == value).count();

                    if count > best_count {
                        (best, best_count) = (value, count);
                    }
                }

                if best_count * 2 > window.len() {
                    out[pixel] = best;
                }
            }
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use crate::{
        Lab, SkyGrid, SkygenBackgroundKind,
        pixelate::{clean_strays, majority, nearest},
    };

    const GRID: SkyGrid = SkyGrid {
        kind: SkygenBackgroundKind::Cube,
        images: 6,
        width: 3,
        height: 3,
    };

    /// Six faces 3 wide: the first holds `first`, and the rest zeros.
    fn faces(first: [u8; 9]) -> Vec<u8> {
        let mut ids = first.to_vec();
        ids.resize(6 * 9, 0);
        ids
    }

    #[test]
    fn a_stray_takes_its_neighbors_commonest_color() {
        let ids = faces([1, 1, 2, 1, 3, 2, 1, 1, 2]);
        let cleaned = clean_strays(&ids, &GRID);

        assert_eq!(cleaned[..9], [1, 1, 2, 1, 1, 2, 1, 1, 2]);
    }

    #[test]
    fn a_neighborhood_s_majority_fills_a_pinhole() {
        let ids = faces([1, 1, 1, 1, 0, 1, 1, 1, 1]);

        assert_eq!(majority(&ids, &GRID)[4], 1);
    }

    #[test]
    fn dithering_picks_between_the_two_nearest_colors() {
        let palette = [Lab([0.0, 0.0, 0.0]), Lab([1.0, 0.0, 0.0])];
        let middle = Lab([0.5, 0.0, 0.0]);

        assert_eq!(nearest(&palette, Lab([0.2, 0.0, 0.0]), 0, 0, 0.0), 0);

        let picks: Vec<usize> = (0..4)
            .map(|column| nearest(&palette, middle, column, 0, 1.0))
            .collect();
        assert_eq!(picks, [1, 0, 1, 0]);
    }
}
