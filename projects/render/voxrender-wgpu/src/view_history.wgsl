// The pass that settles a frame of a `BoxView` against its history: one
// triangle over both eyes. The frame's boxes drew a scene of the target's
// size or smaller. A pixel of the scene holds a hit's color and, in its
// alpha, the code of the hit's depth as `box_view.wgsl`'s `depth_code`
// gives it. Its alpha holds zero where no box drew. The pass gives each of
// the target's pixels the scene's sample nearest its center. It finds where
// the last frame showed the sample's point and mixes the history's color
// there with the sample's. The mix goes to the eyes and to the next frame's
// history, which holds a depth code under each color. `ViewHistory`
// prepends:
//
// 1. `DEPTH_NEAR`, the depth of the nearest code
// 2. `DEPTH_OCTAVES`, the octaves of depth the codes span
// 3. `SKY`, whether the scene holds a sky

// The codes a history's depth lies nearer than a pixel's while both still
// count as one surface.
const SAME: f32 = 1.5 / 255.0;

// The share of its history a pixel drops for each pixel that a nearer
// surface in the history has slid across the pixel's point since the last
// frame. That surface hid the point or stood beside it.
const SLID: f32 = 2.0;

// The pixels from a pixel's center at which a sample adds nothing to the
// pixel. A sample within the pixel adds its whole share.
const WIDE: f32 = 0.85;

// The pixels a point moves across the target while its history weighs as
// much as the frames that took. Each frame a point moves, its pixel reads
// the history between texels, which softens it. A fast point then keeps
// fewer frames, and no fewer than `LEAST`.
const TRAVEL: f32 = 6.0;
const LEAST: f32 = 4.0;

struct Kept {
    // For each eye, what carries a pixel's point to the last frame's clip
    // space. The point is the pixel across the target from -1 to 1 with +Y
    // up, then one over its depth, then 1.
    back: array<mat4x4<f32>, 2>,

    // What a pixel spans of the target's width and height.
    texel: vec2<f32>,

    // The scene's width and height in its pixels.
    scene: vec2<f32>,

    // How far across the scene the frame's eyes shifted every point, as
    // parts of its width and height.
    shift: vec2<f32>,

    // The least share of a sample's color a pixel takes: one part in one
    // more than the frames the history weighs as much as. One where the
    // view has no frame before.
    fresh: f32,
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
    // The scene's pixel whose sample lies nearest the pixel's center, and
    // how many pixels from that center the sample lies. A sample shows the
    // point the shift moved to its pixel's center.
    let spot = corner.clip.xy * kept.texel;
    let cell = clamp(
        vec2<i32>(floor((spot + kept.shift) * kept.scene)),
        vec2<i32>(0),
        vec2<i32>(kept.scene) - 1,
    );
    var now = textureLoad(drawn, cell, corner.eye, 0);
    let aside = ((vec2<f32>(cell) + 0.5) / kept.scene - kept.shift - spot) / kept.texel;
    var own = 1.0 - smoothstep(0.5, WIDE, max(abs(aside.x), abs(aside.y)));

    // The sky draws at the target pixel's center because the scene's samples
    // can be coarser than the target's pixels.
    if SKY && now.a <= 0.0 {
        now = vec4<f32>(shown_sky(spot, spot + kept.shift, corner.eye), 0.0);
        own = 1.0;
    }

    let pixel = spot * 2.0 - 1.0;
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

    // The four codes whose colors the history mixes there, and the nearest
    // of them.
    let codes = textureGather(3, history, history_sampler, across, corner.eye);
    let nearest = max(max(codes.x, codes.y), max(codes.z, codes.w));

    // The share of its history the pixel drops, and the pixels its point
    // has moved since the last frame.
    var dropped = 0.0;
    var moved = 0.0;

    if kept.fresh >= 1.0 || was.w <= 0.0 || any(abs(at) > vec2<f32>(1.0)) {
        // The view has no last frame, or that frame did not show the point.
        dropped = 1.0;
    } else if max(now.a, nearest) >= 1.0 {
        // A hit at the nearest code lies at its depth or nearer. The pass
        // cannot tell how far such a hit has moved.
        dropped = 1.0;
    } else {
        moved = length((at - vec2<f32>(pixel.x, -pixel.y)) * 0.5 / kept.texel);

        // The sample's code as the last frame would give it. `was.w` holds
        // the depth then over the depth now.
        let before = now.a
            - select(0.0, log2(was.w) * (254.0 / 255.0) / DEPTH_OCTAVES, now.a > 0.0);

        if nearest > before + SAME {
            // The history holds a nearer surface. It stays in the mix by
            // how little it has slid from the pixel's point.
            let other = far + slide * nearness(nearest);
            let slid = length((other.xy / other.w - at) * 0.5 / kept.texel);

            dropped = select(1.0, min(slid * SLID, 1.0), other.w > 0.0);
        }
    }

    // The frames the history weighs as much as.
    let frames = max(TRAVEL / max(moved, 1.0e-6), LEAST);
    let share = max(kept.fresh, 1.0 / (frames + 1.0));

    // A sample outside the pixel adds less of itself.
    let fresh = mix(share * own, 1.0, dropped);
    let color = mix(old, now.rgb, fresh);

    // The code of the history's texel nearest the point, as this frame
    // would give it.
    let within = fract(across / kept.texel - 0.5);
    let above = select(codes.w, codes.z, within.x >= 0.5);
    let below = select(codes.x, codes.y, within.x >= 0.5);
    let then = select(above, below, within.y >= 0.5);
    let carried = select(
        0.0,
        clamp(then + log2(max(was.w, 1.0e-6)) * (254.0 / 255.0) / DEPTH_OCTAVES, 1.0 / 255.0, 1.0),
        then > 0.0,
    );

    // A pixel that takes its color from a sample outside it keeps the code
    // of the history it mixes the sample into.
    let code = select(carried, now.a, max(fresh, own) >= 0.5);

    return Settled(vec4<f32>(color, 1.0), vec4<f32>(color, code));
}
