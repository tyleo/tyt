use crate::{BoxView, ShaderLights, TileMasks, ViewSky};
use voxrender::{RenderReflections, SkyBackgroundKind};

/// What stands in for `box_mirror.wgsl` in the module with no ray query,
/// where no ray is cast.
const UNTRACED: &str = "
fn mirrored(origin: vec3<f32>, direction: vec3<f32>, reach: f32) -> vec4<f32> {
    return vec4<f32>(-1.0);
}

fn hidden(origin: vec3<f32>, direction: vec3<f32>, reach: f32) -> bool {
    return false;
}
";

/// What binds the sky for `box_sky.wgsl` in a module whose scene holds one,
/// before its background.
const SKIED: &str = "
@group(0) @binding(11) var<uniform> sky_view: SkyView;
@group(0) @binding(12) var<storage, read> sky_words: array<u32>;
";

/// What stands in for `box_sky.wgsl` in a module whose scene holds no sky.
const SKYLESS: &str = "
fn sky_background_light(direction: vec3<f32>, width: f32) -> vec3<f32> {
    return vec3<f32>(0.0);
}

fn drawn_backdrop(spot: vec2<f32>, eye: u32) -> vec3<f32> {
    return vec3<f32>(0.0);
}
";

/// The WGSL of [`BoxView`]'s shader module, for a tool that compiles it
/// apart from the view.
///
/// Its vertex entries take a vertex's bits at location 0 and a box's three
/// `vec4<u32>`s at locations 1 to 3: `place_near` and `place_held` for a box's
/// back faces, and `place_front` for its faces toward the view. Its fragment
/// entries are `front`, `crossed`, `inside`, `held`, and `solid`. `place_sky`
/// and `sky_halo` draw the halo where no box drew, and `place_sky` and
/// `sky_backdrop` draw a sky's backdrop. `sky_behind_glass` draws the backdrop
/// over boxes' faces that the `FARTHEST` override places at the depth a pass
/// clears to. Group 0 binds a uniform buffer at 0, read-only storage buffers at
/// 1 to 7, a two-layer texture of filterable floats at 8, its sampler at 9,
/// with `traced` an acceleration structure at 10, and with `sky` the sky's
/// uniform buffer at 11, its read-only storage buffer at 12, its background's
/// texture of unfilterable floats at 13, and a non-filtering sampler at 14.
///
/// # Arguments
///
/// 1. `traced`: whether faces cast mirror rays, which takes a device with
///    ray queries
/// 2. `bloom`: the level of an emission's brightest channel that blooms.
///    With it, a fragment adds the halo
/// 3. `source`: with it, the module draws the bloom's source in place of the
///    view: a hit's emission over the `bloom` level times `source`. With
///    `traced`, a hit that a quad hides from the eye draws nothing
/// 4. `glass`: whether the module adds `glass` and `glass_held`, which draw
///    a box's cells that pass light and take dual-source blending
/// 5. `lights`: where the module finds its lights' words in `lit`, and how
///    its point and spot lights shade
/// 6. `codes`: the depth of the nearest depth code and the octaves of depth
///    the codes span. With them, a hit's alpha holds the code of its depth
///    in place of one
/// 7. `sky`: the kind of background of the scene's sky and what the
///    reflections read, for a scene with a sky
pub fn box_view_shader(
    traced: bool,
    bloom: Option<f32>,
    source: Option<f32>,
    glass: bool,
    lights: ShaderLights,
    codes: Option<[f32; 2]>,
    sky: Option<(SkyBackgroundKind, RenderReflections)>,
) -> String {
    let [near, octaves] = codes.unwrap_or([1.0; 2]);
    let kind = sky.map(|(kind, _)| kind);

    let ShaderLights {
        tints,
        lamps,
        baked,
        per_pixel,
    } = lights;

    format!(
        "{}{}const RECORDS: u32 = {}u;\nconst MIRRORS: bool = {traced};\n\
         const MIRROR_CUT: f32 = {:?};\nconst MIRROR_REACH: f32 = {:?};\n\
         const BLOOM: bool = {};\n\
         const BLOOM_THRESHOLD: f32 = {:?};\nconst BLOOM_SOURCE: f32 = {:?};\n\
         const TINTS: u32 = {tints}u;\nconst LAMPS: u32 = {lamps}u;\n\
         const BAKED_LAMPS: bool = {baked};\nconst PIXEL_LAMPS: bool = {per_pixel};\n\
         const DEPTH_CODES: bool = {};\n\
         const DEPTH_NEAR: f32 = {near:?};\nconst DEPTH_OCTAVES: f32 = {octaves:?};\n\
         const SKY: bool = {};\nconst SKY_REFLECTIONS: bool = {};\n\
         {}\n{}\n{}\n{}\n{}\n{}\n{}\n{}",
        if traced {
            "enable wgpu_ray_query;\n"
        } else {
            ""
        },
        if glass {
            "enable dual_source_blending;\n"
        } else {
            ""
        },
        TileMasks::RECORDS,
        BoxView::MIRROR_CUT,
        BoxView::MIRROR_REACH,
        bloom.is_some(),
        bloom.unwrap_or(0.0),
        source.unwrap_or(0.0),
        codes.is_some(),
        sky.is_some(),
        matches!(sky, Some((_, RenderReflections::Sky))),
        include_str!("tonemap.wgsl"),
        include_str!("halo_over.wgsl"),
        match kind {
            Some(kind) => [SKIED, &ViewSky::background_wgsl(kind, 13)].concat(),
            None => SKYLESS.to_owned(),
        },
        if sky.is_some() {
            include_str!("box_sky.wgsl")
        } else {
            ""
        },
        include_str!("box_view.wgsl"),
        if traced {
            include_str!("box_mirror.wgsl")
        } else {
            UNTRACED
        },
        include_str!("mask_march.wgsl"),
        if glass {
            include_str!("box_glass.wgsl")
        } else {
            ""
        }
    )
}
