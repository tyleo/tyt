// The contract's tonemap, Khronos PBR Neutral.
fn tonemap(color: vec3<f32>) -> vec3<f32> {
    let darkest = min(color.r, min(color.g, color.b));
    let offset = select(0.04, darkest - 6.25 * darkest * darkest, darkest < 0.08);
    let lifted = color - offset;
    let peak = max(lifted.r, max(lifted.g, lifted.b));

    if peak < 0.76 {
        return lifted;
    }

    let compressed = 1.0 - 0.0576 / (peak - 0.52);
    let toward_white = 1.0 - 1.0 / (0.15 * (peak - compressed) + 1.0);

    return mix(lifted * (compressed / peak), vec3<f32>(compressed), toward_white);
}
