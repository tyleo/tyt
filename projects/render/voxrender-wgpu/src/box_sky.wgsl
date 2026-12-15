// A sky at infinity, read by direction alone. The including module binds
// `sky_view`, a `SkyView`, and `sky_words`, an `array<u32>`, and defines
// `tonemap`. `ViewSky::background_wgsl` defines `sky_pixel` and
// `SKY_PER_RADIAN` for the sky's kind of background.
//
// `sky_words` holds `SPRITE_WORDS` words a sprite, then each sprite's
// pixels. A pixel is a word of 8-bit sRGB channels, red in the low bits.

struct SkyView {
    // For each eye, what carries a clip point at the nearest depth to a
    // multiple of its world direction from the eye, as the boxes draw. A
    // history shifts these.
    drawn: array<mat4x4<f32>, 2>,

    // The same for each eye as the target shows.
    shown: array<mat4x4<f32>, 2>,

    // The first level's width, the levels, and the sprites.
    background: vec3<u32>,

    // How much light the sky's pixels carry into reflections.
    strength: f32,
}

const SKY_PI: f32 = 3.14159265;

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

// A sprite pixel's channels in linear light, with its alpha.
fn sky_linear(word: u32) -> vec4<f32> {
    let channels = unpack4x8unorm(word);
    let low = channels.rgb <= vec3<f32>(0.04045);
    let curved = pow((channels.rgb + 0.055) / 1.055, vec3<f32>(2.4));

    return vec4<f32>(select(curved, channels.rgb / 12.92, low), channels.a);
}

// The sky's light along `direction` for a reflection lobe `width` wide, from
// the level whose pixels come nearest that width where they are largest.
fn sky_background_light(direction: vec3<f32>, width: f32) -> vec3<f32> {
    let nearest = floor(log2(width * f32(sky_view.background.x) * SKY_PER_RADIAN) + 0.5);
    let level = u32(clamp(nearest, 0.0, f32(sky_view.background.y - 1u)));

    return sky_pixel(direction, level) * sky_view.strength;
}

// The sky as drawn along `direction`, in linear light. Sprites draw only at
// or above the horizon.
fn backdrop(direction: vec3<f32>) -> vec3<f32> {
    var color = sky_pixel(direction, 0u);

    if direction.y < 0.0 {
        return color;
    }

    for (var sprite = 0u; sprite < sky_view.background.z; sprite++) {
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
