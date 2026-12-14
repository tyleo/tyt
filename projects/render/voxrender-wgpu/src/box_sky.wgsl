// A sky at infinity, read by direction alone. A direction picks its face
// and pixel by the contract's rule. The including module binds `sky_view`, a
// `SkyView`, and `sky_words`, an `array<u32>`, and defines `tonemap`.
//
// `sky_words` holds `SPRITE_WORDS` words a sprite, then the cube's levels
// from the largest, then each sprite's pixels. A level holds its faces in
// +X, -X, +Y, -Y, +Z, -Z order, each face's rows top to bottom. A pixel is a
// word of 8-bit sRGB channels, red in the low bits.

struct SkyView {
    // For each eye, what carries a clip point at the nearest depth to a
    // multiple of its world direction from the eye, as the boxes draw. A
    // history shifts these.
    drawn: array<mat4x4<f32>, 2>,

    // The same for each eye as the target shows.
    shown: array<mat4x4<f32>, 2>,

    // The cube's face width, its levels, the sprites, and the cube's first
    // word in `sky_words`.
    cube: vec4<u32>,

    // How much light the sky's pixels carry into reflections.
    strength: f32,
}

// A sprite's words: its center's direction and the tangent of half its
// width, its right and its side in pixels, then its up and its first pixel's
// word.
const SPRITE_WORDS: u32 = 12u;

// The world direction through `spot`, from 0 to 1 across the pixels with +Y
// down, by one of `SkyView`'s matrices. The direction has any length because
// the lookups below read only its angles.
fn sky_direction(inverse: mat4x4<f32>, spot: vec2<f32>) -> vec3<f32> {
    return (inverse * vec4<f32>(spot.x * 2.0 - 1.0, 1.0 - spot.y * 2.0, 1.0, 1.0)).xyz;
}

// The face `direction` looks through: the axis of its largest magnitude,
// toward its sign. A tie goes to the first of X, Y, and Z.
fn cube_face(direction: vec3<f32>) -> u32 {
    let size = abs(direction);

    if size.x >= size.y && size.x >= size.z {
        return select(1u, 0u, direction.x > 0.0);
    }

    if size.y >= size.z {
        return select(3u, 2u, direction.y > 0.0);
    }

    return select(5u, 4u, direction.z > 0.0);
}

// Where `direction` crosses `face`: along the face's right, then its up,
// each from -1 to 1.
fn cube_across(direction: vec3<f32>, face: u32) -> vec2<f32> {
    let d = direction;

    switch face {
        case 0u: {
            return vec2<f32>(d.z, d.y) / d.x;
        }
        case 1u: {
            return vec2<f32>(-d.z, d.y) / -d.x;
        }
        case 2u: {
            return vec2<f32>(d.x, d.z) / d.y;
        }
        case 3u: {
            return vec2<f32>(d.x, -d.z) / -d.y;
        }
        case 4u: {
            return vec2<f32>(-d.x, d.y) / d.z;
        }
        default: {
            return vec2<f32>(d.x, d.y) / -d.z;
        }
    }
}

// The word of the pixel `direction` looks through on `level`.
fn cube_word(direction: vec3<f32>, level: u32) -> u32 {
    let face_width = sky_view.cube.x;
    let width = face_width >> level;
    let face = cube_face(direction);
    let across = cube_across(direction, face);
    let side = f32(width);
    let x = min(u32(max(floor((across.x + 1.0) * 0.5 * side), 0.0)), width - 1u);
    let y = min(u32(max(floor((1.0 - across.y) * 0.5 * side), 0.0)), width - 1u);

    // Each level holds a quarter of the one before.
    let first = sky_view.cube.w + 8u * (face_width * face_width - width * width);

    return sky_words[first + (face * width + y) * width + x];
}

// A word's channels in linear light, with its alpha.
fn sky_linear(word: u32) -> vec4<f32> {
    let channels = unpack4x8unorm(word);
    let low = channels.rgb <= vec3<f32>(0.04045);
    let curved = pow((channels.rgb + 0.055) / 1.055, vec3<f32>(2.4));

    return vec4<f32>(select(curved, channels.rgb / 12.92, low), channels.a);
}

// The sky's light along `direction` for a reflection lobe `width` wide, from
// the level whose pixels come nearest that width.
fn cube_light(direction: vec3<f32>, width: f32) -> vec3<f32> {
    let nearest = floor(log2(width * f32(sky_view.cube.x) * 0.5) + 0.5);
    let level = u32(clamp(nearest, 0.0, f32(sky_view.cube.y - 1u)));

    return sky_linear(cube_word(direction, level)).rgb * sky_view.strength;
}

// The sky as drawn along `direction`, in linear light. Sprites draw only at
// or above the horizon.
fn backdrop(direction: vec3<f32>) -> vec3<f32> {
    var color = sky_linear(cube_word(direction, 0u)).rgb;

    if direction.y < 0.0 {
        return color;
    }

    for (var sprite = 0u; sprite < sky_view.cube.z; sprite++) {
        let at = sprite * SPRITE_WORDS;
        let center = bitcast<vec3<f32>>(vec3<u32>(sky_words[at], sky_words[at + 1u], sky_words[at + 2u]));
        let along = dot(direction, center);

        if along <= 0.0 {
            continue;
        }

        let half = bitcast<f32>(sky_words[at + 3u]) * along;
        let right = bitcast<vec3<f32>>(vec3<u32>(sky_words[at + 4u], sky_words[at + 5u], sky_words[at + 6u]));
        let side = sky_words[at + 7u];
        let up = bitcast<vec3<f32>>(vec3<u32>(sky_words[at + 8u], sky_words[at + 9u], sky_words[at + 10u]));
        let width = f32(side);
        let x = floor((dot(direction, right) / half + 1.0) * 0.5 * width);
        let y = floor((1.0 - dot(direction, up) / half) * 0.5 * width);

        if x < 0.0 || y < 0.0 || x >= width || y >= width {
            continue;
        }

        let pixel = sky_linear(sky_words[sky_words[at + 11u] + u32(y) * side + u32(x)]);

        color = mix(color, pixel.rgb, pixel.a);
    }

    return color;
}

// `halo` as the contract lays it over the sky, premultiplied by its peak.
// Alpha holds the peak, the share of the sky the halo covers.
fn halo_over(halo: vec3<f32>) -> vec4<f32> {
    let peak = min(max(halo.r, max(halo.g, halo.b)), 1.0);

    if peak <= 0.0 {
        return vec4<f32>(0.0);
    }

    return vec4<f32>(tonemap(halo / peak) * peak, peak);
}

// The backdrop at `spot` across the pixels the boxes draw for `eye`.
fn drawn_backdrop(spot: vec2<f32>, eye: u32) -> vec3<f32> {
    return backdrop(sky_direction(sky_view.drawn[eye], spot));
}
