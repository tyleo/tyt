// Each pixel's first hit across every placement, and whether each corner of
// its face sees each light, over `grid_walk.wgsl`. The walk WGSL that
// `HitTrace` appends defines `walk`.

// A shadow ray starts this far in from its face's edges.
const INSET: i32 = 8;

const NO_HIT: u32 = 0xffffffffu;

struct Frame {
    width: u32,
    height: u32,
    placements: u32,
    lights: u32,
}

@group(0) @binding(0) var<uniform> frame: Frame;
@group(0) @binding(1) var<storage, read> placements: array<Placement>;
// Per object: the words its walk reads.
@group(0) @binding(2) var<storage, read> cells: array<u32>;
// Per light and placement: a direction in the grid with w = 0, or the
// light's fixed point in the grid with w = 1.
@group(0) @binding(3) var<storage, read> lights: array<vec4<i32>>;
// Per pixel: placement index, voxel id, face, unused. NO_HIT for a miss.
@group(0) @binding(4) var<storage, read_write> hits: array<vec4<u32>>;
// Per pixel and light: bit c is set when corner c's shadow ray meets no
// surface. Bit 1 of c picks the face's far edge on u, bit 2 on v.
@group(0) @binding(5) var<storage, read_write> shadows: array<u32>;

// `ray` cut to end where it reaches `distance` in world units, one cell
// beyond so that f32 rounding keeps every nearer hit.
fn ending(placement: Placement, ray: Ray, distance: f32) -> Ray {
    let meters = length(placement.scale.xyz * vec3<f32>(ray.direction)) / f32(ONE);
    let reach = (vec3<f32>(ray.origin) + vec3<f32>(ray.direction) * (distance / meters)) / f32(ONE);
    let grid = vec3<f32>(placement.bounds.xyz);
    let end = vec3<i32>(floor(clamp(reach, vec3<f32>(-2.0), grid + 1.0))) + sign(ray.direction);

    return Ray(ray.origin, ray.direction, end, true);
}

// Whether the shadow ray from `origin` in the grid of placement `source`
// toward light `light` meets no surface in any placement.
fn sees_light(origin: vec3<i32>, source: u32, light: u32) -> bool {
    for (var p = 0u; p < frame.placements; p++) {
        let placement = placements[p];

        var start = origin;

        if p != source {
            start = carry(origin, placements[source], placement);
        }

        let toward_light = lights[light * frame.placements + p];

        var ray = Ray(start, toward_light.xyz, vec3<i32>(0), false);

        if toward_light.w == 1 {
            ray = toward(start, toward_light.xyz);
        }

        let hit = walk(placement, ray);

        if hit.found || hit.starts_inside {
            return false;
        }
    }

    return true;
}

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3<u32>) {
    if id.x >= frame.width || id.y >= frame.height {
        return;
    }

    let x = i32(id.x);
    let y = i32(id.y);
    let pixel = id.y * frame.width + id.x;

    var nearest = miss();
    var index = NO_HIT;

    // The walks run last placement first. A scene that lists a containing
    // placement first, as S1 does its room, then ends that walk at the hits
    // inside it.
    for (var q = 0u; q < frame.placements; q++) {
        let p = frame.placements - 1u - q;
        let placement = placements[p];

        var ray = Ray(
            at_pixel(placement.origin, x, y),
            at_pixel(placement.direction, x, y),
            vec3<i32>(0),
            false,
        );

        // A walk past the nearest hit so far cannot win.
        if nearest.found {
            ray = ending(placement, ray, nearest.distance);
        }

        let hit = walk(placement, ray);

        // Hits at one distance go to the earlier placement.
        if hit.found
            && (!nearest.found || hit.distance < nearest.distance
                || (hit.distance == nearest.distance && p < index)) {
            nearest = hit;
            index = p;
        }
    }

    for (var light = 0u; light < frame.lights; light++) {
        shadows[pixel * frame.lights + light] = 0u;
    }

    if !nearest.found {
        hits[pixel] = vec4<u32>(NO_HIT, 0u, 0u, 0u);

        return;
    }

    let placement = placements[index];
    let d = nearest.axis;
    let u = (d + 1) % 3;
    let v = (d + 2) % 3;

    hits[pixel] = vec4<u32>(
        index,
        voxel_of(placement, nearest.position),
        u32(d) * 2u + select(0u, 1u, nearest.upper),
        0u,
    );

    for (var light = 0u; light < frame.lights; light++) {
        var bits = 0u;

        for (var c = 0u; c < 4u; c++) {
            var origin = nearest.position * ONE;

            origin[d] += select(0, ONE, nearest.upper);
            origin[u] += select(INSET, ONE - INSET, (c & 1u) != 0u);
            origin[v] += select(INSET, ONE - INSET, (c & 2u) != 0u);

            if sees_light(origin, index, light) {
                bits |= 1u << c;
            }
        }

        shadows[pixel * frame.lights + light] = bits;
    }
}
