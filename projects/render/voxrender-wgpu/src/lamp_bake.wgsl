// Bakes the diffuse light of a view's baked point and spot lights at face
// corners, into the words `LampLayout` lays out. An invocation bakes one
// record cell of a tile some baked lamp reaches. The cell's word tells
// which of its faces the lamps can light and where those faces' words lie.
// A corner takes each lamp's light as `box_view.wgsl`'s `lamps_light`
// reaches a face there, times the cosine on the face, wherever the lamp's
// corner shadow leaves the corner lit. A corner's word holds the sum's
// three channels as 8-bit parts of two to the power in its high byte, less
// 128.

// A lamp's first corner word where it casts no shadow.
const NO_CORNERS: u32 = 0xffffffffu;

struct Bake {
    // The cell a dispatch's bake ends before, then the first it bakes.
    cells: u32,
    first: u32,

    // The first of the lamps' terms in `lit`, 12 words a lamp as
    // `box_view.wgsl`'s `lamps_light` reads them.
    terms: u32,
}

// A tile some baked lamp reaches.
struct Tile {
    // The tile's low corner in the world, then the first of its baked words
    // in `lit`.
    origin: vec3<f32>,
    words: u32,

    // A cell's step along x in the world, then the first of the tile's
    // lamps' entries.
    x: vec3<f32>,
    entries: u32,

    // A cell's step along y, then the count of the tile's lamps.
    y: vec3<f32>,
    count: u32,

    // A cell's step along z, then the place in `recorded` of the tile's
    // first record cell.
    z: vec3<f32>,
    recorded: u32,
}

@group(0) @binding(0) var<uniform> bake: Bake;
@group(0) @binding(1) var<storage, read> tiles: array<Tile>;
// Two words an entry: a lamp's place among the view's lamps, then the first
// of its corner words for the tile in `lit`, or `NO_CORNERS`.
@group(0) @binding(2) var<storage, read> entries: array<u32>;
// Per record cell: its tile, above the 12 bits of its index in the tile.
@group(0) @binding(3) var<storage, read> recorded: array<u32>;
@group(0) @binding(4) var<storage, read_write> lit: array<u32>;

// The light lamp `lamp` sheds on a face of unit `normal` at `point` in the
// world, before the face's material.
fn lamp_light(lamp: u32, point: vec3<f32>, normal: vec3<f32>) -> vec3<f32> {
    let at = bake.terms + 12u * lamp;
    let place = bitcast<vec4<f32>>(vec4<u32>(lit[at], lit[at + 1u], lit[at + 2u], lit[at + 3u]));

    let to_light = place.xyz - point;
    let squared = dot(to_light, to_light);

    // glTF's window toward the range.
    let ratio = squared * place.w * place.w;
    let window = 1.0 - ratio * ratio;

    if window <= 0.0 || squared <= 0.0 {
        return vec3<f32>(0.0);
    }

    let toward = to_light * inverseSqrt(squared);
    let cosine = dot(normal, toward);

    if cosine <= 0.0 {
        return vec3<f32>(0.0);
    }

    let shine = bitcast<vec4<f32>>(vec4<u32>(lit[at + 4u], lit[at + 5u], lit[at + 6u], lit[at + 7u]));
    let cone = bitcast<vec4<f32>>(vec4<u32>(lit[at + 8u], lit[at + 9u], lit[at + 10u], lit[at + 11u]));
    let ramp = clamp(-dot(cone.xyz, toward) * shine.w + cone.w, 0.0, 1.0);

    return shine.rgb * (window * window * ramp * ramp / squared * cosine);
}

// `light` as a baked word.
fn packed(light: vec3<f32>) -> u32 {
    let most = max(light.r, max(light.g, light.b));

    if most <= 0.0 {
        return 0u;
    }

    let power = clamp(ceil(log2(most)), -127.0, 127.0);

    return pack4x8unorm(vec4<f32>(light * exp2(-power), (power + 128.0) / 255.0));
}

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let at = bake.first + id.x;

    if at >= bake.cells {
        return;
    }

    let entry = recorded[at];
    let tile = tiles[entry >> 12u];
    let rank = at - tile.recorded;
    let axes = array<vec3<f32>, 3>(tile.x, tile.y, tile.z);

    // A cell's index in its tile takes y first.
    let cell = vec3<f32>(vec3<u32>((entry >> 4u) & 15u, (entry >> 8u) & 15u, entry & 15u));

    let faces = lit[tile.words + rank];

    var out = tile.words + (faces >> 6u);

    for (var face = 0u; face < 6u; face++) {
        if ((faces >> face) & 1u) == 0u {
            continue;
        }

        let d = face >> 1u;
        let up = (face & 1u) == 1u;
        let normal = normalize(axes[d]) * select(-1.0, 1.0, up);

        // The corners lie along the axis after the face's, then the one
        // after that, as `box_view.wgsl`'s `across_face` mixes them.
        for (var c = 0u; c < 4u; c++) {
            var corner = cell;

            corner[d] += select(0.0, 1.0, up);
            corner[(d + 1u) % 3u] += f32(c & 1u);
            corner[(d + 2u) % 3u] += f32(c >> 1u);

            let point = tile.origin + axes[0] * corner.x + axes[1] * corner.y + axes[2] * corner.z;

            var light = vec3<f32>(0.0);

            for (var n = 0u; n < tile.count; n++) {
                let lamp = entries[2u * (tile.entries + n)];
                let corners = entries[2u * (tile.entries + n) + 1u];

                // A corner the lamp's shadow darkens takes none of its light.
                if corners != NO_CORNERS && ((lit[corners + rank] >> (face * 4u + c)) & 1u) == 0u {
                    continue;
                }

                light += lamp_light(lamp, point, normal);
            }

            lit[out + c] = packed(light);
        }

        out += 4u;
    }
}
