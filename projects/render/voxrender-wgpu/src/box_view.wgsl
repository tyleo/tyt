// A shaded view of the boxes around each tile's live cells, over
// `mask_march.wgsl`. Multiview passes draw both eyes. A hit shades as the
// contract's opaque surface under one sun, the point and spot lights that
// reach its tile, and the hemispheres. `BoxView` prepends:
//
// 1. `RECORDS`, the offset in a tile's words of its cells' records
// 2. `MIRRORS`, whether a face can cast a mirror ray
// 3. `MIRROR_CUT`, the reflectance share a mirror ray runs down to
// 4. `MIRROR_REACH`, the least cells a mirror ray reaches
// 5. `BLOOM`, whether a fragment adds the halo
// 6. `BLOOM_THRESHOLD`, the brightest channel's emission level that blooms
// 7. `BLOOM_SOURCE`, the scale on a hit's emission over the threshold in a
//    module that draws the bloom's source in place of the view, else zero
// 8. `TINTS`, how far past a cell's word in `lit` its tint lies, or zero
//    where the scene keeps none
// 9. `LAMPS`, the first of the point and spot lights' words in `lit`, as
//    `LampLayout` lays them out, or zero for a scene with none
// 10. `BAKED_LAMPS`, whether some lamp's light bakes at each face corner
// 11. `PIXEL_LAMPS`, whether some lamp shades per pixel
// 12. `DEPTH_CODES`, whether a hit's alpha holds the code of its depth
// 13. `DEPTH_NEAR`, the depth of the nearest code
// 14. `DEPTH_OCTAVES`, the octaves of depth the codes span
// 15. `SKY`, whether the scene holds a sky
//
// `BoxView` adds `mirrored`, `hidden`, and `box_sky.wgsl`'s
// `sky_background_light`, `halo_over`, and `drawn_backdrop`.

// Every eye is a perspective view.
const RAY_W: f32 = 1.0;

// The part of a cell a mirror ray starts off its face.
const MIRROR_START: f32 = 1.0 / 64.0;

// The part of a cell short of a glowing hit where the eye's ray to it ends.
// The gap keeps the hit's face from hiding the hit.
const SOURCE_SHORT: f32 = 0.25;

// What a clip position's w scales by to give the nearest depth that stays
// inside the view.
const HELD: f32 = 0.999999;

// A lamp's first corner word where it casts no shadow.
const NO_CORNERS: u32 = 0xffffffffu;

// A tile's first baked word where no baked lamp reaches it.
const NO_BAKE: u32 = 0xffffffffu;

struct Frame {
    // The unit direction to the sun in the world.
    sun: vec4<f32>,

    // The sun's color times its strength.
    sunlight: vec4<f32>,

    // The hemisphere's light on a face that looks up, then on one that looks
    // down.
    sky: vec4<f32>,
    ground: vec4<f32>,

    // The count of the scene's placements. Each eye has a `Place` for each,
    // the first eye's first.
    placements: u32,

    // What a pixel spans of the target's width and height.
    texel: vec2<f32>,

    // Each eye in the world.
    eyes: array<vec4<f32>, 2>,

    // Each eye's hole, where a foveated inset's view draws in its place:
    // its left, bottom, right, and top across the eye from -1 to 1.
    holes: array<vec4<f32>, 2>,
}

struct Place {
    // The placement's grid-to-clip matrix for the eye.
    clip: mat4x4<f32>,

    // The eye in the grid, and in w the cells of the grid within which a
    // box holds the eye.
    ray: vec4<f32>,

    // The world direction of each of the grid's axes, then the meters a
    // cell spans along it.
    axes: array<vec4<f32>, 3>,
}

// Whose cell a hit holds.
struct Source {
    // The offset of the tile's words in `bits`.
    tile: u32,

    // The index of the eye's `Place`.
    place: u32,

    // The tile's first material in `materials`.
    materials: u32,

    // The first of the tile's words in `lit`.
    lit: u32,

    // The eye in the tile's cells.
    ray: vec3<f32>,

    // The world direction from the eye to the fragment's point, at any
    // length.
    toward: vec3<f32>,

    // The fragment's pixel in the target, then its depth, then one over the
    // depth along the eye's axis of the fragment's point.
    pixel: vec4<f32>,
}

// A corner of the triangle that covers an eye.
struct Sky {
    // Invariant, because the backdrop draws where its depth equals the
    // cleared depth.
    @builtin(position) @invariant clip: vec4<f32>,

    @location(0) @interpolate(flat) eye: u32,
}

struct Box {
    @builtin(position) clip: vec4<f32>,

    // The point in the tile's cells.
    @location(0) point: vec3<f32>,

    // `Place::ray` from the tile's low corner.
    @location(1) @interpolate(flat) ray: vec3<f32>,

    // The box's low cell in the tile, then the corner past its high cell.
    @location(2) @interpolate(flat) low: vec3<f32>,
    @location(3) @interpolate(flat) high: vec3<f32>,

    // The depth an orthographic ray loses over a unit of its direction. Zero
    // under a perspective view.
    @location(4) @interpolate(flat) fall: f32,

    // The axis of the fragment's face, plus 4 on the box's high face.
    @location(5) @interpolate(flat) face: u32,

    // The offset of the tile's words in `bits`, then the index of the
    // eye's `Place`.
    @location(6) @interpolate(flat) words: vec2<u32>,

    // The first of the box's entries in `crossers`, their count, and the
    // index of the eye's first `Place`.
    @location(7) @interpolate(flat) crossers: vec3<u32>,

    // The tile's first material in `materials`, then the first of its
    // words in `lit`. Both ride here to spare a fragment a dependent read.
    @location(8) @interpolate(flat) shading: vec2<u32>,

    // The world direction from the eye to the point, at any length. With it
    // a fragment reads one of its placement's axes in place of all three.
    @location(9) toward: vec3<f32>,
}

@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var<storage, read> places: array<Place>;
// Per object: its shaded `TileMasks` words.
@group(0) @binding(2) var<storage, read> bits: array<u32>;
// Three words per material of each tile's materials: its base color and
// metalness, its emission and roughness, and its reflectance at normal
// incidence and occlusion strength.
@group(0) @binding(3) var<storage, read> materials: array<vec4<f32>>;
// Three words per box: its low cell and its placement's index, the corner
// past its high cell and the offset of its tile's words, then the first of
// its entries in `crossers`, their count, the tile's first material in
// `materials`, and the first of the tile's words in `lit`.
@group(0) @binding(4) var<storage, read> boxes: array<vec4<u32>>;
// Two words per `BoxCrosser`: the low corner of the shared space with the
// other box's index in `boxes` as w's bits, plus `SOLID` for a solid box,
// then the high corner.
@group(0) @binding(5) var<storage, read> crossers: array<vec4<f32>>;
// Each placement's `LitCorners` words. A word's high 8 bits hold its
// cell's place among its tile's materials. With `TINTS`, each cell's tint
// follows them: the share of the sun's light that reaches the cell, as four
// 8-bit parts of one. With `LAMPS`, the lamps' words follow.
@group(0) @binding(6) var<storage, read> lit: array<u32>;
// `BoxBloom`'s halo, a layer an eye.
@group(0) @binding(8) var bloom: texture_2d_array<f32>;
@group(0) @binding(9) var bloom_sampler: sampler;

// The box's vertex at grid point `grid` for `eye`, on the face of code
// `face`. `low`, `high`, and `more` hold the box's words as `boxes` lays
// them out.
fn vertex_of(
    eye: u32,
    grid: vec3<u32>,
    face: u32,
    low: vec4<u32>,
    high: vec4<u32>,
    more: vec4<u32>,
) -> Box {
    let tile = low.xyz & vec3<u32>(0xfffffff0u);
    let index = eye * frame.placements + low.w;
    let clip = places[index].clip * vec4<f32>(vec3<f32>(grid), 1.0);
    let ray = places[index].ray.xyz - vec3<f32>(tile);

    // The eye's ray to the corner, in cells and then in the world.
    let cells = vec3<f32>(grid) - places[index].ray.xyz;
    let axes = places[index].axes;
    let toward = axes[0].xyz * (cells.x * axes[0].w)
        + axes[1].xyz * (cells.y * axes[1].w)
        + axes[2].xyz * (cells.z * axes[2].w);

    // A corner whose position or ray is not finite goes to the origin,
    // where its box draws nothing.
    return Box(
        select(vec4<f32>(0.0), clip, sound(clip, vec4<f32>(ray, 0.0))),
        vec3<f32>(grid - tile),
        ray,
        vec3<f32>(low.xyz - tile),
        vec3<f32>(high.xyz - tile),
        0.0,
        face,
        vec2<u32>(high.w, index),
        vec3<u32>(more.xy, eye * frame.placements),
        more.zw,
        toward,
    );
}

// Whether the boxes' vertex entries place corners at the depth a pass clears
// to. Their faces then draw only where no box drew.
override FARTHEST: bool = false;

// A corner of the back faces `inside` shades, its depth scaled by `NEARER`.
@vertex
fn place_near(
    @builtin(view_index) eye: u32,
    @location(0) corner: u32,
    @location(1) low: vec4<u32>,
    @location(2) high: vec4<u32>,
    @location(3) more: vec4<u32>,
) -> Box {
    var box = vertex_of(eye, corner_of(corner, low, high), corner_face(corner), low, high, more);

    box.clip.z = select(box.clip.z * NEARER, 0.0, FARTHEST);

    return box;
}

// `place_near` for the back faces `held` shades, at the nearest depth. A box
// that does not hold the eye draws nothing.
@vertex
fn place_held(
    @builtin(view_index) eye: u32,
    @location(0) corner: u32,
    @location(1) low: vec4<u32>,
    @location(2) high: vec4<u32>,
    @location(3) more: vec4<u32>,
) -> Box {
    var box = vertex_of(eye, corner_of(corner, low, high), corner_face(corner), low, high, more);

    let ray = places[eye * frame.placements + low.w].ray;
    let holds = all(ray.xyz >= vec3<f32>(low.xyz) - ray.w) && all(ray.xyz <= vec3<f32>(high.xyz) + ray.w);

    box.clip.z = select(box.clip.w * HELD, 0.0, FARTHEST);
    box.clip = select(vec4<f32>(0.0), box.clip, holds);

    return box;
}

// A corner of the box's three faces toward the eye, which `vertex` picks
// as `front_of` reads it.
@vertex
fn place_front(
    @builtin(view_index) eye: u32,
    @location(0) vertex: u32,
    @location(1) low: vec4<u32>,
    @location(2) high: vec4<u32>,
    @location(3) more: vec4<u32>,
) -> Box {
    let ray = places[eye * frame.placements + low.w].ray.xyz;
    let front = front_of(vertex, ray, low.xyz, high.xyz);
    var box = vertex_of(eye, front.grid, front.face, low, high, more);

    if FARTHEST {
        box.clip.z = 0.0;
    }

    return box;
}

// A corner of a triangle over the eye, at the depth a pass clears to.
@vertex
fn place_sky(@builtin(vertex_index) vertex: u32, @builtin(view_index) eye: u32) -> Sky {
    let across = vec2<f32>(f32(vertex & 1u), f32(vertex >> 1u)) * 4.0 - 1.0;

    return Sky(vec4<f32>(across, 0.0, 1.0), eye);
}

// A corner of the eye's hole at the nearest depth, which keeps every box
// behind it from drawing.
@vertex
fn place_hole(
    @builtin(vertex_index) vertex: u32,
    @builtin(view_index) eye: u32,
) -> @builtin(position) vec4<f32> {
    let hole = frame.holes[eye];
    let corner = vec2<f32>(f32(vertex & 1u), f32(vertex >> 1u));

    return vec4<f32>(mix(hole.xy, hole.zw, corner), 1.0, 1.0);
}

// The hole's fragments: black under the code of the nearest depth, which
// a history drops.
@fragment
fn hole() -> @location(0) vec4<f32> {
    return vec4<f32>(0.0, 0.0, 0.0, 1.0);
}

// The halo where no box drew. Over a sky, the halo covers the backdrop by its
// peak. Without one, it adds the halo's change to the hemisphere's light a
// pass cleared the target to.
@fragment
fn sky_halo(sky: Sky) -> @location(0) vec4<f32> {
    let halo = textureSampleLevel(bloom, bloom_sampler, sky.clip.xy * frame.texel, sky.eye, 0.0).rgb;

    if SKY {
        return halo_over(halo);
    }

    return vec4<f32>(tonemap(frame.sky.rgb + halo) - tonemap(frame.sky.rgb), 0.0);
}

// The sky's backdrop where no box drew.
@fragment
fn sky_backdrop(sky: Sky) -> @location(0) vec4<f32> {
    return vec4<f32>(drawn_backdrop(sky.clip.xy * frame.texel, sky.eye), 1.0);
}

// The sky's backdrop behind glass under a history, with alpha at the depth
// code of no hit.
@fragment
fn sky_behind_glass(
    @builtin(position) clip: vec4<f32>,
    @builtin(view_index) eye: u32,
) -> @location(0) vec4<f32> {
    return vec4<f32>(drawn_backdrop(clip.xy * frame.texel, eye), 0.0);
}

// A row of 16 cells along z: their bits, and above them the tile's record
// cells before the row.
alias Cells = u32;

fn cells_at(tile: u32, bit: i32) -> Cells {
    return bits[tile + (u32(bit) >> 4u)];
}

fn live_in(cells: Cells, bit: i32) -> bool {
    return ((cells >> (u32(bit) & 15u)) & 1u) == 1u;
}

fn source_of(box: Box) -> Source {
    return Source(
        box.words.x,
        box.words.y,
        box.shading.x,
        box.shading.y,
        box.ray,
        box.toward,
        box.clip,
    );
}

// The depth of the fragment's point in its box, in its placement's clip
// space.
fn point_depth(box: Box) -> f32 {
    let place = places[box.words.y];
    let clip = place.clip * vec4<f32>(place.ray.xyz + box.point - box.ray, 1.0);

    return clip.z / clip.w;
}

// The box at `index` of `boxes`, as the eye's ray along `direction` through
// `box` meets it.
fn other_of(box: Box, direction: vec3<f32>, index: u32) -> Other {
    let low = boxes[index * 3u];
    let high = boxes[index * 3u + 1u];
    let more = boxes[index * 3u + 2u];
    let tile = low.xyz & vec3<u32>(0xfffffff0u);
    let place = box.crossers.z + low.w;
    let own = places[box.words.y];
    let its = places[place];

    // The direction in meters, then in the other grid's cells.
    let world = own.axes[0].xyz * (direction.x * own.axes[0].w)
        + own.axes[1].xyz * (direction.y * own.axes[1].w)
        + own.axes[2].xyz * (direction.z * own.axes[2].w);

    return Other(
        high.w,
        vec3<f32>(low.xyz - tile),
        vec3<f32>(high.xyz - tile),
        its.ray.xyz - vec3<f32>(tile),
        vec3<f32>(dot(its.axes[0].xyz, world) / its.axes[0].w, dot(its.axes[1].xyz, world) / its.axes[1].w, dot(its.axes[2].xyz, world) / its.axes[2].w),
        Source(high.w, place, more.z, more.w, its.ray.xyz - vec3<f32>(tile), box.toward, box.clip),
    );
}

// A face's four values of `bits` bits each, from the low bits of `packed`
// up, as a part of their greatest.
fn corners_of(packed: u32, bits: u32) -> vec4<f32> {
    let greatest = (1u << bits) - 1u;

    return vec4<f32>((vec4<u32>(packed) >> (vec4<u32>(0u, 1u, 2u, 3u) * bits)) & vec4<u32>(greatest))
        / f32(greatest);
}

// The value at a point of a face from its corners' `values`. The point
// lies `along.x` of the way across the face on the axis after the face's,
// and `along.y` on the axis after that.
fn across_face(values: vec4<f32>, along: vec2<f32>) -> f32 {
    return mix(mix(values.x, values.y, along.x), mix(values.z, values.w, along.x), along.y);
}

// The code of `depth` along an eye's axis, as `view_history.wgsl` reads it
// back: one at `DEPTH_NEAR` or nearer, and a 255th at `DEPTH_OCTAVES`
// doublings of it or past them. Zero stays free for a pixel no box drew.
fn depth_code(depth: f32) -> f32 {
    let far = clamp(log2(depth / DEPTH_NEAR) / DEPTH_OCTAVES, 0.0, 1.0);

    return (255.0 - 254.0 * far) / 255.0;
}

// The hemispheres' light from the unit `direction`, with the sky meeting
// the ground over a band `width` wide in the direction's +Y.
fn sky_light(direction: vec3<f32>, width: f32) -> vec3<f32> {
    return mix(frame.ground.rgb, frame.sky.rgb, clamp(0.5 + direction.y / (2.0 * width), 0.0, 1.0));
}

// The light a reflection reads along the unit `direction` for a lobe `width`
// wide, from the sky's image or else the hemispheres.
fn reflected_light(direction: vec3<f32>, width: f32) -> vec3<f32> {
    if SKY {
        return sky_background_light(direction, width);
    }

    return sky_light(direction, width);
}

// The `light` that arrives along the unit `toward` off a face of unit
// `normal` toward the unit `view`, with no shadow: the contract's direct
// term, Lambert over `diffuse` and GGX with Smith visibility and Schlick's
// Fresnel from `reflectance`, under the GGX alpha whose square is `alpha2`.
fn direct_light(
    normal: vec3<f32>,
    view: vec3<f32>,
    toward: vec3<f32>,
    light: vec3<f32>,
    diffuse: vec3<f32>,
    reflectance: vec3<f32>,
    alpha2: f32,
) -> vec3<f32> {
    let n_dot_l = dot(normal, toward);

    if n_dot_l <= 0.0 {
        return vec3<f32>(0.0);
    }

    let cosine = dot(normal, view);
    let n_dot_v = max(cosine, 1.0e-4);

    // The half vector toward + view has the length sqrt(2 + 2 v.l). Its dot
    // products then come from the view's and the sun's.
    let v_dot_l = dot(view, toward);
    let unit = inverseSqrt(2.0 + 2.0 * v_dot_l);
    let n_dot_h = max((n_dot_l + cosine) * unit, 0.0);
    let v_dot_h = max((1.0 + v_dot_l) * unit, 0.0);
    let grazing = 1.0 - v_dot_h;
    let grazing2 = grazing * grazing;
    let fresnel = reflectance + (1.0 - reflectance) * (grazing2 * grazing2 * grazing);
    let spread = n_dot_h * n_dot_h * (alpha2 - 1.0) + 1.0;

    // GGX's distribution times Smith's visibility, under one division.
    let lobe = (0.5 / 3.14159265) * alpha2
        / (spread * spread
            * (n_dot_l * sqrt(n_dot_v * n_dot_v * (1.0 - alpha2) + alpha2)
                + n_dot_v * sqrt(n_dot_l * n_dot_l * (1.0 - alpha2) + alpha2)));

    return ((1.0 - fresnel) * diffuse * (1.0 / 3.14159265) + fresnel * lobe) * n_dot_l * light;
}

// The first word of the list of the lamps that reach the tile whose first
// word in `lit` is `first`, or zero for a tile none reaches.
fn lamp_list(first: u32) -> u32 {
    let bits = lit[LAMPS];
    let table = lit[LAMPS + 1u];
    let mask = (1u << bits) - 1u;

    var slot = (first * 0x9e3779b1u) >> (32u - bits);

    for (var probe = 0u; probe <= mask; probe++) {
        let key = lit[table + slot * 2u];

        if key == first + 1u {
            return lit[table + slot * 2u + 1u];
        }

        if key == 0u {
            break;
        }

        slot = (slot + 1u) & mask;
    }

    return 0u;
}

// The light that the per-pixel lamps in the tile's list at `list` shed on
// a face at `point` in the world, the face `face` of the cell at `rank`
// among its tile's record cells. The point lies `along` the face.
// `normal`, `view`, `diffuse`, `reflectance`, and `alpha2` are
// `direct_light`'s.
fn lamps_light(
    list: u32,
    rank: u32,
    face: u32,
    along: vec2<f32>,
    point: vec3<f32>,
    normal: vec3<f32>,
    view: vec3<f32>,
    diffuse: vec3<f32>,
    reflectance: vec3<f32>,
    alpha2: f32,
) -> vec3<f32> {
    var color = vec3<f32>(0.0);

    let count = lit[list + 1u];

    for (var n = 0u; n < count; n++) {
        let lamp = lit[list + 2u + 2u * n];

        // The lamp's position and one over its range, its light and the
        // cone's scale, then the cone's axis and offset.
        let at = LAMPS + 2u + 12u * lamp;
        let place = bitcast<vec4<f32>>(vec4<u32>(lit[at], lit[at + 1u], lit[at + 2u], lit[at + 3u]));

        let to_light = place.xyz - point;
        let squared = dot(to_light, to_light);

        // glTF's window toward the range.
        let ratio = squared * place.w * place.w;
        let window = 1.0 - ratio * ratio;

        if window <= 0.0 || squared <= 0.0 {
            continue;
        }

        let toward = to_light * inverseSqrt(squared);

        if dot(normal, toward) <= 0.0 {
            continue;
        }

        let shine = bitcast<vec4<f32>>(vec4<u32>(lit[at + 4u], lit[at + 5u], lit[at + 6u], lit[at + 7u]));
        let cone = bitcast<vec4<f32>>(vec4<u32>(lit[at + 8u], lit[at + 9u], lit[at + 10u], lit[at + 11u]));
        let ramp = clamp(-dot(cone.xyz, toward) * shine.w + cone.w, 0.0, 1.0);

        if ramp <= 0.0 {
            continue;
        }

        // The inverse square under the window, times the ramp across the
        // cone.
        var reach = window * window * ramp * ramp / squared;
        let corners = lit[list + 3u + 2u * n];

        if corners != NO_CORNERS {
            reach *= across_face(corners_of((lit[corners + rank] >> (face * 4u)) & 15u, 1u), along);
        }

        color += direct_light(normal, view, toward, shine.rgb * reach, diffuse, reflectance, alpha2);
    }

    return color;
}

// A baked word's light, as `lamp_bake.wgsl` packs it.
fn unpacked_light(word: u32) -> vec3<f32> {
    let parts = unpack4x8unorm(word);

    return parts.rgb * exp2(parts.a * 255.0 - 128.0);
}

// The baked light at a point `along` a face whose corners' words start at
// `first`.
fn baked_light(first: u32, along: vec2<f32>) -> vec3<f32> {
    let low = mix(unpacked_light(lit[first]), unpacked_light(lit[first + 1u]), along.x);
    let high = mix(unpacked_light(lit[first + 2u]), unpacked_light(lit[first + 3u]), along.x);

    return mix(low, high, along.y);
}

// The shaded color of `cell` in `source`'s tile, hit across the face on the
// one axis of `across`. `cells` holds the cell's bit. `ahead` marks the axes
// the ray moves up. The hit lies at `at` in the tile's cells, along a ray of
// `direction` in them.
fn surface(
    source: Source,
    cells: Cells,
    cell: vec3<i32>,
    across: vec3<bool>,
    ahead: vec3<bool>,
    at: vec3<f32>,
    direction: vec3<f32>,
) -> vec4<f32> {
    let tile = source.tile;
    let up = !any(across & ahead);
    let face = select(select(4u, 2u, across.y), 0u, across.x) + u32(up);

    // The cell's place among its tile's record cells. The place indexes the
    // cell's word in `lit` and its record of its faces' occlusion.
    let rank = (cells >> 16u) + countOneBits(cells & ((1u << u32(cell.z)) - 1u));
    let light = lit[source.lit + rank];
    let open = bits[tile + RECORDS + rank * 2u + (face >> 2u)] >> ((face & 3u) * 8u);
    let material = source.materials + (light >> 24u);
    let base = materials[material * 3u];
    let glow = materials[material * 3u + 1u];
    let gloss = materials[material * 3u + 2u];

    if BLOOM_SOURCE > 0.0 {
        // The emission's part over the threshold, where no opaque quad
        // hides the hit from its eye.
        let peak = max(glow.r, max(glow.g, glow.b));

        if peak <= BLOOM_THRESHOLD {
            return vec4<f32>(0.0);
        }

        let meters = length(source.toward) * dot(at - source.ray, direction) / dot(direction, direction);
        let short = places[source.place].axes[face >> 1u].w * SOURCE_SHORT;
        let origin = frame.eyes[u32(source.place >= frame.placements)].xyz;

        if hidden(origin, normalize(source.toward), max(meters - short, 0.0)) {
            return vec4<f32>(0.0);
        }

        return vec4<f32>(glow.rgb * ((peak - BLOOM_THRESHOLD) / peak * BLOOM_SOURCE), 1.0);
    }

    // Where the hit lies across the face, on the axis after the face's and
    // on the one after that.
    let within = at - vec3<f32>(cell);
    let along = clamp(
        select(select(within.xy, within.zx, across.y), within.yz, across.x),
        vec2<f32>(0.0),
        vec2<f32>(1.0),
    );

    let side = places[source.place].axes[face >> 1u];
    let normal = select(-side.xyz, side.xyz, up);

    let occlusion = across_face(corners_of(open, 2u), along);
    let lights = (light >> (face * 4u)) & 15u;

    let view = -normalize(source.toward);

    let metallic = base.a;
    let roughness = glow.a;
    let alpha = max(roughness * roughness, 1.0e-3);
    let alpha2 = alpha * alpha;
    let reflectance = gloss.rgb;
    let cosine = dot(normal, view);

    var color = glow.rgb;

    let diffuse = base.rgb * (1.0 - metallic);

    // The sun, scaled by the light that reaches the face's corners.
    if lights != 0u {
        var sun = direct_light(normal, view, frame.sun.xyz, frame.sunlight.rgb, diffuse, reflectance, alpha2)
            * across_face(corners_of(lights, 1u), along);

        if TINTS != 0u {
            sun *= unpack4x8unorm(lit[source.lit + rank + TINTS]).rgb;
        }

        color += sun;
    }

    // The hemispheres on the face.
    let unblocked = 1.0 - gloss.a * (1.0 - occlusion);

    color += sky_light(normal, 1.0) * base.rgb * ((1.0 - metallic) * unblocked);

    // The second eye's places follow the first's.
    let eye = u32(source.place >= frame.placements);

    if LAMPS != 0u {
        let list = lamp_list(source.lit);

        if list != 0u {
            // The baked lamps' light under the face's diffuse share at
            // normal incidence.
            if BAKED_LAMPS {
                let baked = lit[list];

                if baked != NO_BAKE {
                    // The cell's word holds its lit faces' bits under where
                    // their words start.
                    let faces = lit[baked + rank];

                    if ((faces >> face) & 1u) != 0u {
                        let first = baked + (faces >> 6u) + 4u * countOneBits(faces & ((1u << face) - 1u));

                        color += baked_light(first, along) * diffuse * (1.0 - reflectance)
                            * (1.0 / 3.14159265);
                    }
                }
            }

            if PIXEL_LAMPS {
                // The hit lies this many of the eye's rays to the
                // fragment's point from the eye.
                let reach = dot(at - source.ray, direction) / dot(direction, direction);
                let point = frame.eyes[eye].xyz + source.toward * reach;

                color += lamps_light(list, rank, face, along, point, normal, view, diffuse, reflectance, alpha2);
            }
        }
    }

    // The sky along the face's mirror ray. Where no ray is cast, the face's
    // occlusion stands in for what one would meet.
    let mirror = normal * (2.0 * cosine) - view;
    let sky = reflected_light(mirror, alpha);
    var reflected = sky * unblocked;

    // The contract's reflection. What the mirror ray meets shows by the
    // share of the face's lobe that lands within two cells of it. The ray
    // runs to where that share of the reflectance falls to `MIRROR_CUT`. A
    // face casts none that would end within `MIRROR_REACH` cells.
    let most = max(reflectance.r, max(reflectance.g, reflectance.b));
    let far = sqrt(max(most / MIRROR_CUT - 1.0, 0.0)) / alpha;

    if MIRRORS && alpha < 1.0 && far > MIRROR_REACH {
        // The hit lies this many of the eye's rays to the fragment's point
        // from the eye.
        let reach = dot(at - source.ray, direction) / dot(direction, direction);
        let point = frame.eyes[eye].xyz + source.toward * reach;
        let met = mirrored(point + normal * (side.w * MIRROR_START), mirror, far * side.w);

        // The occlusion darkens the lobe's rough share.
        reflected = sky * (1.0 - alpha * (1.0 - unblocked));

        if met.a >= 0.0 {
            // The cells to the quad. A quad within two cells lies in the
            // face's crease. The face's occlusion stands in for the quad's.
            let away = met.a / side.w;
            let seen = met.rgb * mix(unblocked, 1.0, min(away / 2.0, 1.0));

            reflected = mix(reflected, seen, 1.0 / (1.0 + alpha * alpha * away * away));
        }
    }

    color += reflected * reflectance;

    if BLOOM {
        color += textureSampleLevel(bloom, bloom_sampler, source.pixel.xy * frame.texel, eye, 0.0).rgb;
    }

    var code = 1.0;

    if DEPTH_CODES {
        // The hit lies this many of the eye's rays to the fragment's point
        // from the eye, and its depth scales as that.
        let reach = dot(at - source.ray, direction) / dot(direction, direction);

        code = depth_code(reach / source.pixel.w);
    }

    return vec4<f32>(tonemap(color), code);
}
