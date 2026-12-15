// A cube background's lookup. `sky_background` holds the faces as its
// layers and the levels as its mips, in an sRGB format that reads a pixel in
// linear light.
//
// The GPU's cube read along (x, y, -z) picks the contract's pixel along
// (x, y, z) once the faces toward +Z and -Z trade layers, so the layers run
// +X, -X, +Y, -Y, -Z, +Z. A direction on the edge between two faces can
// read either.

// A level's pixels across a radian where they are largest, over its width.
const SKY_PER_RADIAN: f32 = 0.5;

// The linear color of the pixel `direction` looks through on `level`.
fn sky_pixel(direction: vec3<f32>, level: u32) -> vec3<f32> {
    let flipped = vec3<f32>(direction.xy, -direction.z);

    return textureSampleLevel(sky_background, sky_sampler, flipped, f32(level)).rgb;
}
