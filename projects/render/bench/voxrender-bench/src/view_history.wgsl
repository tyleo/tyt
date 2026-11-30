// The pass that settles a frame of a `BoxView` against its history: one
// triangle over both eyes. A pixel of the frame holds a hit's color and, in
// its alpha, the code of the hit's depth as `box_view.wgsl`'s `depth_code`
// gives it. Its alpha holds zero where no box drew. The pass finds where the
// last frame showed the pixel's point and mixes the history's color there
// with the pixel's. The mix goes to the eyes and to the next frame's
// history, which keeps the pixel's code. `ViewHistory` prepends:
//
// 1. `DEPTH_NEAR`, the depth of the nearest code
// 2. `DEPTH_OCTAVES`, the octaves of depth the codes span

// The codes a history's depth lies nearer than a pixel's while both still
// count as one surface.
const SAME: f32 = 1.5 / 255.0;

// The share of the new frame's color a pixel gains for each pixel that a
// nearer surface in the history has slid across the pixel's point since the
// last frame. That surface hid the point or stood beside it.
const SLID: f32 = 2.0;

struct Kept {
    // For each eye, what carries a pixel's point to the last frame's clip
    // space. The point is the pixel across the target from -1 to 1 with +Y
    // up, then one over its depth, then 1.
    back: array<mat4x4<f32>, 2>,

    // What a pixel spans of the target's width and height.
    texel: vec2<f32>,

    // The share of the new frame's color a pixel takes where the history
    // holds its surface. One where the view has no frame before.
    fresh: f32,

    // The depth at which the scene's finest cell spans a pixel.
    grain: f32,

    // The pixels a cell spans up to which a moving pixel keeps its whole
    // share of the history, and from which it keeps none. Cells a few
    // pixels wide shimmer as a view moves, as a far forest's trees of a few
    // cells each do. Wider cells draw clean, and a history would soften
    // them.
    fine: f32,
    coarse: f32,
}

struct Corner {
    @builtin(position) clip: vec4<f32>,

    @location(0) @interpolate(flat) eye: u32,
}

struct Settled {
    @location(0) shown: vec4<f32>,

    @location(1) held: vec4<f32>,
}

@group(0) @binding(0) var<uniform> kept: Kept;
// What the frame's boxes drew, a layer an eye.
@group(0) @binding(1) var drawn: texture_2d_array<f32>;
// What the last frame settled to.
@group(0) @binding(2) var history: texture_2d_array<f32>;
@group(0) @binding(3) var history_sampler: sampler;

@vertex
fn corner(@builtin(vertex_index) vertex: u32, @builtin(view_index) eye: u32) -> Corner {
    let across = vec2<f32>(f32(vertex & 1u), f32(vertex >> 1u)) * 4.0 - 1.0;

    return Corner(vec4<f32>(across, 0.0, 1.0), eye);
}

// One over the depth `code` stands for, or zero for the code of no hit.
fn nearness(code: f32) -> f32 {
    if code <= 0.0 {
        return 0.0;
    }

    return exp2((code - 1.0) * (255.0 / 254.0) * DEPTH_OCTAVES) / DEPTH_NEAR;
}

// The history's color at `across` by one bilinear read.
fn history_at(across: vec2<f32>, eye: u32) -> vec3<f32> {
    return textureSampleLevel(history, history_sampler, across, eye, 0.0).rgb;
}

// The history's color at `across` under a Catmull-Rom filter. A bilinear
// read softens the history each frame a view moves. The filter keeps the
// history's edges. Five bilinear reads stand in for the filter's 16
// texels. The four corner texels hold the least of its weight and go
// unread.
fn sharp(across: vec2<f32>, eye: u32) -> vec3<f32> {
    let at = across / kept.texel;
    let center = floor(at - 0.5) + 0.5;
    let part = at - center;

    // The filter's weights on the four texels along each axis.
    let w0 = part * (-0.5 + part * (1.0 - 0.5 * part));
    let w1 = 1.0 + part * part * (-2.5 + 1.5 * part);
    let w2 = part * (0.5 + part * (2.0 - 1.5 * part));
    let w3 = part * part * (-0.5 + 0.5 * part);

    // One read between the two middle texels takes both their weights.
    let w12 = w1 + w2;
    let p0 = (center - 1.0) * kept.texel;
    let p12 = (center + w2 / w12) * kept.texel;
    let p3 = (center + 2.0) * kept.texel;

    let color = history_at(vec2<f32>(p12.x, p12.y), eye) * (w12.x * w12.y)
        + history_at(vec2<f32>(p0.x, p12.y), eye) * (w0.x * w12.y)
        + history_at(vec2<f32>(p3.x, p12.y), eye) * (w3.x * w12.y)
        + history_at(vec2<f32>(p12.x, p0.y), eye) * (w12.x * w0.y)
        + history_at(vec2<f32>(p12.x, p3.y), eye) * (w12.x * w3.y);

    // The weights along an axis sum to one, which gives the five reads'
    // weights this sum.
    let total = w12.x + w12.y - w12.x * w12.y;

    // The filter's outer weights are negative. The color stays at zero or
    // above.
    return max(color / total, vec3<f32>(0.0));
}

@fragment
fn settle(corner: Corner) -> Settled {
    let now = textureLoad(drawn, vec2<i32>(corner.clip.xy), corner.eye, 0);
    let pixel = corner.clip.xy * kept.texel * 2.0 - 1.0;
    let back = kept.back[corner.eye];

    // Where the last frame showed the points of the pixel's ray: a point
    // one over `near` deep lay at `far + slide * near`.
    let far = back * vec4<f32>(pixel.x, -pixel.y, 0.0, 1.0);
    let slide = back[2];
    let near = nearness(now.a);
    let was = far + slide * near;
    let at = was.xy / was.w;
    let across = vec2<f32>(at.x, -at.y) * 0.5 + 0.5;
    let old = sharp(across, corner.eye);

    // The nearest of the four codes whose colors the history mixes there.
    let codes = textureGather(3, history, history_sampler, across, corner.eye);
    let nearest = max(max(codes.x, codes.y), max(codes.z, codes.w));
    let held = nearness(nearest);

    var fresh = kept.fresh;

    if was.w <= 0.0 || any(abs(at) > vec2<f32>(1.0)) {
        // The last frame did not show the point.
        fresh = 1.0;
    } else if max(now.a, nearest) >= 1.0 {
        // A hit at the nearest code lies at its depth or nearer. The pass
        // cannot tell how far such a hit has moved.
        fresh = 1.0;
    } else {
        // The pixel's code as the last frame would give it. `was.w` holds
        // the depth then over the depth now.
        let code = now.a - select(0.0, log2(was.w) * (254.0 / 255.0) / DEPTH_OCTAVES, now.a > 0.0);

        if nearest > code + SAME {
            // The history holds a nearer surface. It stays in the mix by
            // how little it has slid from the pixel's point.
            let other = far + slide * held;
            let slid = length((other.xy / other.w - at) * 0.5 / kept.texel);

            fresh = select(1.0, min(fresh + slid * SLID, 1.0), other.w > 0.0);
        }

        // A point that has moved a pixel across the target keeps no history
        // where its cells or the history's are coarse.
        let moved = length((at - vec2<f32>(pixel.x, -pixel.y)) * 0.5 / kept.texel);
        let span = kept.grain * max(near, held);

        fresh = mix(fresh, 1.0, smoothstep(kept.fine, kept.coarse, span) * min(moved, 1.0));
    }

    let color = mix(old, now.rgb, fresh);

    return Settled(vec4<f32>(color, 1.0), vec4<f32>(color, now.a));
}
