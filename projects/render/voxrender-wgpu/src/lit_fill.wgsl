// A scene's lit corners under one light, a `LitCorners` word a record cell,
// over `grid_walk.wgsl`. The light can be directional or sit at a point. An
// invocation fills one record cell. It casts the contract's ray
// from each corner of each face toward the light with no opaque cell before
// it, through the placements that can shadow its tile. A ray toward a point
// ends there. A corner is lit where some of the light reaches it. The
// cell's tint takes the mean over its lit corners of what the materials on
// the way pass.
//
// A cell of a material that passes light fills as a glass cell. Its word
// takes the mean of the light on the corners of its surfaces: its faces
// along the light's axes onto a cell of another material that passes
// light, or onto none. A ray starts on the face and moves toward the
// light, so it tells what falls on the face from the light's side. Only a
// directional light's fill holds glass cells.

// A shadow ray starts this far in from its face's edges.
const INSET: i32 = 8;

// What an opaque cell holds in place of a material's key.
const SOLID: u32 = 0xffffffffu;

// The bit of a tile's word that marks a tile whose keys follow its bits,
// and the words of a tile's bits.
const KEYED: u32 = 0x80000000u;
const BIT_WORDS: u32 = 128u;

// The bits of a word that hold its lit corners. The fill keeps the rest.
const LIT: u32 = 0xffffffu;

// The place in `bases` of a tile that takes no base words.
const NO_BASE: u32 = 0xffffffffu;

// The flag of a tile that fills only the faces some eye can see. Its other
// faces keep their corners.
const SEEN: u32 = 1u;

// The cells off a face's plane where an eye still counts as seeing it,
// which covers the rounding of the eyes' move into a grid.
const SEEN_MARGIN: f32 = 0.0625;

// The flag of a tile whose corners read the still map before they walk.
const MAPPED: u32 = 2u;

// The meters along the light a corner must lie past a texel's words to
// take what they tell, `still_map.rs`'s `MARGIN`.
const MAP_MARGIN: f32 = 0.01;

// What the still map tells of a corner's light.
const STILL_LIT: u32 = 0u;
const STILL_DARK: u32 = 1u;
const STILL_UNKNOWN: u32 = 2u;

struct Fill {
    // The cell a dispatch's fill ends before, then the first it fills.
    cells: u32,
    first: u32,

    // How far past a cell's word in `lit` its tint lies, or zero for a
    // scene that keeps no tints.
    tints: u32,

    // Where the entries of the tiles' casters start in `tiles`.
    casters: u32,

    // The eyes in the world, for the tiles that fill only the faces some
    // eye can see.
    left: vec4<f32>,
    right: vec4<f32>,

    // The still map that a tile with `MAPPED` reads at the start of
    // `bases`: its low corner across the light, then the texels a meter.
    map: vec4<f32>,

    // The map's width and height in texels.
    map_size: vec4<u32>,

    // The map's two axes across the light, then the direction toward it.
    map_axes: array<vec4<f32>, 3>,
}

struct Light {
    // The direction to the light in a placement's grid with w = 0, or the
    // light's fixed point in the grid with w = 1.
    toward: vec4<i32>,

    // For a directional light, a face on each of the grid's axes: one minus
    // the cosine between its normal and the light, to the fifth power.
    fades: vec4<f32>,
}

@group(0) @binding(0) var<uniform> fill: Fill;
@group(0) @binding(1) var<storage, read> placements: array<Placement>;
// Per object: its cells by tile, as `CasterTiles` lays them out.
@group(0) @binding(2) var<storage, read> cells: array<u32>;
// Per light: a `Light` for each placement.
@group(0) @binding(3) var<storage, read> lights: array<Light>;
// Twelve words per placed tile, in three parts:
//
// 1. its low corner and its placement
// 2. the first of its casters' entries, their count, the word in `lit` of
//    its first record cell, and that cell's place in `recorded`
// 3. the place in `bases` of its first record cell's base word, or
//    `NO_BASE`, then its flags, then how many of its casters' entries hold
//    still, which come first, then the first of its light's entries in
//    `lights`
//
// From `Fill::casters` on, the entries list the placements that can shadow
// each placed tile.
@group(0) @binding(4) var<storage, read> tiles: array<u32>;
// Per record cell: its placed tile, above the 12 bits of its index in the
// tile.
@group(0) @binding(5) var<storage, read> recorded: array<u32>;
// Per record cell: its word of lit corners, then with `Fill::tints` its
// tint as four 8-bit parts of one.
@group(0) @binding(6) var<storage, read_write> lit: array<u32>;
// Three per material key: what its surface passes at most, under the share
// no voxel covers, then its reflectance at normal incidence, then what that
// rises by toward grazing.
@group(0) @binding(7) var<storage, read> passes: array<vec4<f32>>;
// From the start, a refill's still map as `StillMap::words` lays it out.
// Then per record cell of a tile with base words: its lit corners under the
// placements that hold still. The tile's casters can only darken them.
@group(0) @binding(8) var<storage, read> bases: array<u32>;

// Which component of a vector `axis` picks, without a dynamic index.
fn pick_f32(vector: vec3<f32>, axis: i32) -> f32 {
    return select(select(vector.x, vector.y, axis == 1), vector.z, axis == 2);
}

// `world`, a point in the world, in `placement`'s grid, in cells.
fn in_grid(placement: Placement, world: vec3<f32>) -> vec3<f32> {
    let inverse = vec4<f32>(-placement.rotation.xyz, placement.rotation.w);

    return rotate(inverse, world - placement.position.xyz) / placement.scale.xyz;
}

// What the still map tells of the light at `origin` in `placement`'s grid.
fn still_light(placement: Placement, origin: vec3<i32>) -> u32 {
    let local = vec3<f32>(origin) / f32(ONE) * placement.scale.xyz;
    let world = placement.position.xyz + rotate(placement.rotation, local);
    let u = dot(fill.map_axes[0].xyz, world);
    let v = dot(fill.map_axes[1].xyz, world);
    let w = dot(fill.map_axes[2].xyz, world);
    let column = floor((vec2<f32>(u, v) - fill.map.xy) * fill.map.z);

    if any(column < vec2<f32>(0.0)) || any(column >= vec2<f32>(fill.map_size.xy)) {
        return STILL_LIT;
    }

    let at = 2u * (u32(column.y) * fill.map_size.x + u32(column.x));

    if w < bitcast<f32>(bases[at + 1u]) - MAP_MARGIN {
        return STILL_DARK;
    }

    if w > bitcast<f32>(bases[at]) + MAP_MARGIN {
        return STILL_LIT;
    }

    return STILL_UNKNOWN;
}

// Words `part * 4` to `part * 4 + 3` of placed tile `tile`.
fn tile_part(tile: u32, part: u32) -> vec4<u32> {
    let at = tile * 12u + part * 4u;

    return vec4<u32>(tiles[at], tiles[at + 1u], tiles[at + 2u], tiles[at + 3u]);
}

// The word of the tile that holds `position` of `placement`'s grid.
fn tile_word(placement: Placement, position: vec3<i32>) -> u32 {
    let counts = (placement.bounds.xyz + vec3<i32>(15)) >> vec3<u32>(4u);
    let tile = position >> vec3<u32>(4u);

    return cells[placement.cells.x + u32((tile.x * counts.y + tile.y) * counts.z + tile.z)];
}

// What the cell at `position` of `placement`'s grid holds, in the tile of
// word `tile`: zero when empty, `SOLID` when opaque, else the key of its
// material, which passes light.
fn key_in(placement: Placement, tile: u32, position: vec3<i32>) -> u32 {
    if tile == 0u {
        return 0u;
    }

    let local = vec3<u32>(position) & vec3<u32>(15u);
    let index = (local.x * 16u + local.y) * 16u + local.z;
    let first = placement.cells.x + (tile & ~KEYED);

    if ((cells[first + (index >> 5u)] >> (index & 31u)) & 1u) != 0u {
        return SOLID;
    }

    if (tile & KEYED) == 0u {
        return 0u;
    }

    return (cells[first + BIT_WORDS + (index >> 1u)] >> ((index & 1u) * 16u)) & 0xffffu;
}

// What the cell at `position` of `placement`'s grid holds, as `key_in`
// tells it, and zero outside the grid.
fn key_at(placement: Placement, position: vec3<i32>) -> u32 {
    if any(position < vec3<i32>(0)) || any(position >= placement.bounds.xyz) {
        return 0u;
    }

    return key_in(placement, tile_word(placement, position), position);
}

// The contract's pass of `material`: the share of the light in each channel
// that continues past its surface across a face of `fade`.
fn pass_of(material: u32, fade: f32) -> vec3<f32> {
    let most = passes[material * 3u];
    let reflectance = passes[material * 3u + 1u].rgb + passes[material * 3u + 2u].rgb * fade;

    return most.a + most.rgb * (1.0 - reflectance);
}

// The steps a mirrored walk takes up one axis before its step `room + 1`
// up another.
//
// 1. `error`: the walk's error term between the two axes, over zero where
//    the other axis steps next. A caller adds one where the other axis is
//    the lower, which steps first in a tie
// 2. `toward`: the ray's direction along the axis
// 3. `room`: the steps up the other axis that come first
// 4. `over`: the ray's direction along the other axis
fn steps_before(error: i32, toward: i32, room: i32, over: i32) -> i32 {
    let left = room * toward - ((error + ONE - 1) >> FRACTION_BITS);

    return select(0, left / over + 1, left >= 0);
}

// The steps a mirrored walk takes up each axis before the step that leaves
// the box of `room` more cells up each axis. `error` holds the walk's error
// terms at its cell. The sums count an error term in whole cells, rounded
// up, because a term 15 cells off the ray passes i32.
fn stride(room: vec3<i32>, error: vec3<i32>, direction: vec3<i32>) -> vec3<i32> {
    // The signs of the walk's error terms at the box's far corner. The
    // walk's next step from there leaves the box up `out`.
    let corner = ((error + vec3<i32>(ONE - 1)) >> vec3<u32>(FRACTION_BITS)) + vec3<i32>(
        room.x * direction.y - room.y * direction.x,
        room.x * direction.z - room.z * direction.x,
        room.y * direction.z - room.z * direction.y,
    );
    let first = select(0, 1, corner.x > 0);
    let out = select(first, 2, select(corner.y, corner.z, first == 1) > 0);

    if out == 0 {
        return vec3<i32>(
            room.x,
            steps_before(1 - error.x, direction.y, room.x, direction.x),
            steps_before(1 - error.y, direction.z, room.x, direction.x),
        );
    }

    if out == 1 {
        return vec3<i32>(
            steps_before(error.x, direction.x, room.y, direction.y),
            room.y,
            steps_before(1 - error.z, direction.z, room.y, direction.y),
        );
    }

    return vec3<i32>(
        steps_before(error.y, direction.x, room.z, direction.z),
        steps_before(error.z, direction.y, room.z, direction.z),
        room.z,
    );
}

// What one placement's grid passes of the light along `ray` in each channel,
// through voxrender's integer walk in i32 alone. `fades` holds the fade of a
// face on each axis.
//
// The ray pays the material it starts in at normal incidence and pays no
// exit from it. It then pays each material it enters, and each it leaves for
// an empty cell, the grid's edge, or a material that passes light. An opaque
// cell passes nothing.
fn passed(placement: Placement, ray: Ray, fades: vec3<f32>) -> vec3<f32> {
    let mirrored = enter(placement, ray);

    if !mirrored.found {
        return vec3<f32>(1.0);
    }

    let bounds = placement.bounds.xyz;
    let origin = mirrored.origin;
    let direction = mirrored.direction;
    let flip = mirrored.flip;
    let last = mirrored.last;
    let entry = mirrored.entry;

    var cell = mirrored.cell;
    var through = vec3<f32>(1.0);

    // The walk's cell in the grid, counted down on a mirrored axis, then its
    // tile and the tile's word. The starting `tile` lies outside the grid.
    var position = select(cell, bounds - vec3<i32>(1) - cell, flip);
    var tile = vec3<i32>(-2);
    var word = 0u;

    // The material of the cell the ray is in, and whether the ray is yet
    // to leave the material it starts in.
    var inside = 0u;
    var started = false;

    if entry < 0 {
        tile = position >> vec3<u32>(4u);
        word = tile_word(placement, position);
        inside = key_in(placement, word, position);

        if inside != 0u {
            if inside == SOLID {
                return vec3<f32>(0.0);
            }

            through = pass_of(inside, 0.0);
            started = true;
        }
    }

    if all(direction == vec3<i32>(0)) {
        return through;
    }

    for (var a = 0; a < 3; a++) {
        if a != entry && cell[a] > last[a] {
            return through;
        }
    }

    var error = error_at(cell, origin, direction);

    // A step up each axis changes the error terms by these.
    let change = ONE * direction;
    let x_change = vec3<i32>(change.y, change.z, 0);
    let y_change = vec3<i32>(-change.x, 0, change.z);
    let z_change = vec3<i32>(0, -change.x, -change.y);

    let toward = select(vec3<i32>(1), vec3<i32>(-1), flip);
    let steps = bounds.x + bounds.y + bounds.z + 3;

    for (var n = 0; n < steps; n++) {
        let first = select(0, 1, error.x > 0);
        let axis = select(first, 2, select(error.y, error.z, first == 1) > 0);
        let fade = select(select(fades.x, fades.y, axis == 1), fades.z, axis == 2);

        cell += select(vec3<i32>(0), vec3<i32>(1), axis_mask(axis));

        // Only the stepped axis can pass its last cell, at the grid's
        // edge.
        if any(cell > last) {
            if inside != 0u && !started {
                through *= pass_of(inside, fade);
            }

            return through;
        }

        error += select(select(x_change, y_change, axis == 1), z_change, axis == 2);
        position += select(vec3<i32>(0), toward, axis_mask(axis));

        let next = position >> vec3<u32>(4u);

        if any(next != tile) {
            tile = next;
            word = tile_word(placement, position);
        }

        let material = key_in(placement, word, position);

        if material != inside {
            if material == SOLID {
                return vec3<f32>(0.0);
            }

            if inside != 0u && !started {
                through *= pass_of(inside, fade);
            }

            if material != 0u {
                through *= pass_of(material, fade);
            }

            inside = material;
            started = false;
        }

        // The walk crosses a tile with no live cell in one stride, which
        // ends at the last of the ray's cells in the tile and the grid.
        if word == 0u {
            let within = position & vec3<i32>(15);
            let room = min(select(vec3<i32>(15) - within, within, flip), last - cell);
            let strides = stride(room, error, direction);

            cell += strides;
            position += toward * strides;
            error += x_change * strides.x + y_change * strides.y + z_change * strides.z;
        }
    }

    return through;
}

// What reaches `origin` in the grid of placement `source` of the light
// whose entries in `lights` start at `light`, in each channel, through the
// `count` casters' entries from `first`.
fn light_through(origin: vec3<i32>, source: u32, first: u32, count: u32, light: u32) -> vec3<f32> {
    var through = vec3<f32>(1.0);

    for (var n = 0u; n < count; n++) {
        let p = tiles[fill.casters + first + n];
        let placement = placements[p];

        var start = origin;

        if p != source {
            start = carry(origin, placements[source], placement);
        }

        let toward_light = lights[light + p];

        var ray = Ray(start, toward_light.toward.xyz, vec3<i32>(0), false);
        var fades = toward_light.fades.xyz;

        // A ray toward a point fades by its direction.
        if toward_light.toward.w == 1 {
            ray = toward(start, toward_light.toward.xyz);

            let meters = abs(vec3<f32>(ray.direction) * placement.scale.xyz);
            let off = 1.0 - meters / max(length(meters), 1.0e-30);

            fades = off * off * off * off * off;
        }

        through *= passed(placement, ray, fades);

        if all(through == vec3<f32>(0.0)) {
            break;
        }
    }

    return through;
}

@compute @workgroup_size(64)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    let at = fill.first + id.x;

    if at >= fill.cells {
        return;
    }

    let entry = recorded[at];
    let tile = tile_part(entry >> 12u, 0u);
    let shadowers = tile_part(entry >> 12u, 1u);
    let flags = tile_part(entry >> 12u, 2u);
    let base_at = flags.x;
    let seen = (flags.y & SEEN) != 0u;
    let mapped = (flags.y & MAPPED) != 0u;
    let source = tile.w;
    let placement = placements[source];
    let out = shadowers.z + at - shadowers.w;
    let light = flags.w;
    let own = lights[light + source].toward;
    let toward = own.xyz;

    // A cell's index in its tile takes y first.
    let cell = vec3<i32>(tile.xyz)
        + vec3<i32>(vec3<u32>((entry >> 4u) & 15u, (entry >> 8u) & 15u, entry & 15u));

    var word = 0u;

    // The corners a tile's base words leave dark stay dark.
    var base = LIT;

    if base_at != NO_BASE {
        base = bases[base_at + at - shadowers.w];
    }

    // The light the lit corners take, and their count.
    var light_in = vec3<f32>(0.0);
    var corners = 0.0;

    let key = key_at(placement, cell);

    if key != SOLID {
        for (var n = 0; n < 6; n++) {
            let d = n >> 1u;
            let up = (n & 1) == 1;

            if pick(toward, d) == 0 {
                continue;
            }

            var beside = cell;

            beside[d] += select(-1, 1, up);

            let other = key_at(placement, beside);

            if other == key || other == SOLID {
                continue;
            }

            let u = (d + 1) % 3;
            let v = (d + 2) % 3;

            for (var c = 0u; c < 4u; c++) {
                var origin = cell * ONE;

                origin[d] += select(0, ONE, up);
                origin[u] += select(INSET, ONE - INSET, (c & 1u) != 0u);
                origin[v] += select(INSET, ONE - INSET, (c & 2u) != 0u);

                light_in += light_through(origin, source, shadowers.x, shadowers.y, light);
                corners += 1.0;
            }
        }

        lit[out] = pack4x8unorm(vec4<f32>(light_in / max(corners, 1.0), 0.0));

        return;
    }

    var left = vec3<f32>(0.0);
    var right = vec3<f32>(0.0);

    if seen {
        left = in_grid(placement, fill.left.xyz);
        right = in_grid(placement, fill.right.xyz);
    }

    // The corners of the faces no eye can see, which keep their bits.
    var kept = 0u;

    for (var d = 0; d < 3; d++) {
        var along = pick(toward, d);

        // A point lights the face on the axis whose plane it lies past.
        if own.w == 1 {
            let low = pick(cell, d) * ONE;

            along = select(select(0, -1, along < low), 1, along > low + ONE);
        }

        if along == 0 {
            continue;
        }

        // The face on the axis that looks toward the light.
        let up = along > 0;
        var front = cell;

        front[d] += select(-1, 1, up);

        if key_at(placement, front) == SOLID {
            continue;
        }

        if seen {
            let plane = f32(pick(cell, d) + select(0, 1, up));
            let to_left = pick_f32(left, d) - plane;
            let to_right = pick_f32(right, d) - plane;
            let shows = select(
                min(to_left, to_right) < SEEN_MARGIN,
                max(to_left, to_right) > -SEEN_MARGIN,
                up,
            );

            if !shows {
                kept |= 0xfu << (4u * (2u * u32(d) + u32(up)));

                continue;
            }
        }

        let u = (d + 1) % 3;
        let v = (d + 2) % 3;

        for (var c = 0u; c < 4u; c++) {
            let bit = 1u << (4u * (2u * u32(d) + u32(up)) + c);

            if (base & bit) == 0u {
                continue;
            }

            var origin = cell * ONE;

            origin[d] += select(0, ONE, up);
            origin[u] += select(INSET, ONE - INSET, (c & 1u) != 0u);
            origin[v] += select(INSET, ONE - INSET, (c & 2u) != 0u);

            // A corner the still casters leave lit walks only the moving
            // ones.
            var first = shadowers.x;
            var count = shadowers.y;

            if mapped {
                let still = still_light(placement, origin);

                if still == STILL_DARK {
                    continue;
                }

                if still == STILL_LIT {
                    first += flags.z;
                    count -= flags.z;
                }
            }

            let through = light_through(origin, source, first, count, light);

            if any(through > vec3<f32>(0.0)) {
                word |= bit;
                light_in += through;
                corners += 1.0;
            }
        }
    }

    lit[out] = (lit[out] & (~LIT | kept)) | word;

    if fill.tints != 0u {
        lit[out + fill.tints] = pack4x8unorm(vec4<f32>(light_in / max(corners, 1.0), 0.0));
    }
}
