// An equirectangular background's lookup. `sky_background` holds the image
// as its one layer and the levels as its mips, in an sRGB format that reads
// a pixel in linear light.

// A level's pixels across a radian, over its width.
const SKY_PER_RADIAN: f32 = 0.5 / SKY_PI;

// The column and row `direction` looks through on an image `width` pixels
// wide.
fn equirect_texel(direction: vec3<f32>, width: u32) -> vec2<u32> {
    let azimuth = atan2(direction.x, -direction.z);
    let elevation = atan2(direction.y, length(direction.xz));
    let height = width / 2u;
    let x = floor((azimuth / (2.0 * SKY_PI) + 0.5) * f32(width));
    let y = floor((0.5 - elevation / SKY_PI) * f32(height));

    return vec2<u32>(min(u32(max(x, 0.0)), width - 1u), min(u32(max(y, 0.0)), height - 1u));
}

// The linear color of the pixel `direction` looks through on `level`.
fn sky_pixel(direction: vec3<f32>, level: u32) -> vec3<f32> {
    let width = sky_view.background.x >> level;

    return textureLoad(sky_background, equirect_texel(direction, width), 0u, level).rgb;
}
