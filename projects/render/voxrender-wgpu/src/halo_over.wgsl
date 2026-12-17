// `halo` as the contract lays it over a backdrop, premultiplied by its peak.
// Alpha holds the peak, the share of the backdrop the halo covers.
fn halo_over(halo: vec3<f32>) -> vec4<f32> {
    let peak = min(max(halo.r, max(halo.g, halo.b)), 1.0);

    if peak <= 0.0 {
        return vec4<f32>(0.0);
    }

    return vec4<f32>(tonemap(halo / peak) * peak, peak);
}
