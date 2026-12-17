use crate::{
    BObjectTile, BTileObject, BViewBox, BoxBindings, BoxBloom, BoxCrosser, BoxDraw, BoxFaces,
    BoxHide, BoxLists, BoxOrder, BoxPart, BoxRun, BoxSorter, BoxWords, BuiltParts, DetailTree,
    Error, EyeField, Gpu, HIT_PARTS, LampLayout, LitLayout, MaskTile, MoverBox, MoverFill,
    MoverTlas, PlacedBox, Result, SavedPipelines, ShaderLights, SortedBoxes, StillMap, TileMasks,
    TileMover, TilePlacement, TileScene, TlasBuild, ViewBoxes, ViewEye, ViewHistory, ViewLights,
    ViewMaterials, ViewMovers, ViewOptions, ViewPages, ViewParts, ViewSky, ViewTarget,
    bounds_around, box_corners, box_view_shader, eye_texture, quad_tlas, storage_words, to_word,
};
use branded_id::{IdVec, UsizeId};
use bytemuck::{Pod, Zeroable};
use std::{mem::offset_of, sync::Arc, time::Instant};
use ty_math::{
    TyLinSrgbF32, TyLinSrgbF64, TyMatrix4x4F64, TyTransformF64, TyVector3F64, TyVector4F64,
};
use voxrender::{RenderBloom, grid_point, tonemap};
use wgpu::{
    Buffer, BufferBindingType, BufferDescriptor, BufferUsages, Color, CommandEncoder, Device,
    Features, FilterMode, Queue, SamplerDescriptor, ShaderModuleDescriptor, ShaderRuntimeChecks,
    ShaderSource, ShaderStages, TextureFormat, TextureUsages, TextureView, TextureViewDescriptor,
    util::{BufferInitDescriptor, DeviceExt},
};

/// The standard deviations of the bloom's widest blur that the halo reaches
/// past what glows.
const REACH_SIGMAS: f64 = 3.0;

/// The cells past a box within which the box counts as holding an eye.
/// Such a box draws over whatever stands before it, so the reach stays a
/// sliver of a cell.
const REACH: f64 = 1.0 / 64.0;

/// The headset meters past a head's reach that the cover of a sort for a
/// head at rest reaches.
const SLACK: f64 = 0.25;

/// The share of a pixel a hidden box keeps inside a shadow's sides, which
/// covers the rasterizer's rounding of a corner.
const KEPT: f64 = 0.25;

/// The part of a foveated inset's width and height that its hole in the
/// eyes spans about its middle. Past the hole the eyes draw what the
/// runtime blends with the inset's edge.
const HOLE: f64 = 0.8;

/// The fewest boxes a scene needs for its view to test them. A smaller
/// scene hides too few boxes to pay for the test.
const TESTED: usize = 4096;

/// A shaded view of a scene's boxes for both eyes of a headset, and for
/// the views of its foveated inset where [`ViewOptions::insets`] asks. A
/// frame draws each pair of eyes in multiview passes over a two-layer
/// target with depth in [`BoxView::DEPTH`]. The opaque boxes draw nearest
/// first, in the order a `BoxSorter` keeps for the head. A frame leaves
/// out the boxes hidden from both eyes.
///
/// A hit shades as the contract's opaque surface under the scene's first
/// sun and its hemispheres, with corner occlusion and the sun's corner
/// shadows. On a device with ray queries, a face's mirror ray traces the
/// scene's opaque quads. The quad a mirror ray meets shades flat with no
/// shadow. Elsewhere a face reflects the sky alone. A scene's sky draws
/// where no box does, before the glass. Where the scene blooms, a fragment
/// adds the halo before the tonemap.
///
/// On a device with dual-source blending, the cells that pass light draw
/// after the opaque ones, farthest first. They tint the sun's light on the
/// faces behind them. Elsewhere those cells do not draw.
///
/// A view that keeps a history draws each frame's boxes to a texture of
/// the history's and settles them into the target as [`ViewHistory`]
/// describes. [`draw_at`](Self::draw_at) sets how much of that texture a
/// frame's boxes draw at.
pub struct BoxView {
    /// What draws each pair of eyes: the headset's eyes, then the views of
    /// a foveated inset where the options ask for them.
    pairs: Vec<EyePair>,

    /// The scene's boxes, which the sorters' threads read too.
    lists: Arc<BoxLists>,

    /// The fewest pixels one of an object's cells spans before a coarser
    /// copy's cells draw in its place, as the options or
    /// [`merge_under`](Self::merge_under) set them.
    finest: f64,

    /// How many degrees each eye's field can turn before the boxes need a
    /// new sort.
    turn: f32,

    /// The target's format.
    format: TextureFormat,

    /// The target's width and height.
    size: [u32; 2],

    /// The width and height the boxes draw at: the target's, or those
    /// [`draw_at`](Self::draw_at) set within a history's scene.
    drawn: [u32; 2],

    /// Each placement's transform and its grid-to-world matrix.
    placements: Vec<(TyTransformF64, TyMatrix4x4F64)>,

    /// The scene meters past a box of any placement within which the box
    /// holds an eye: `REACH` of the widest cell.
    reach: f64,

    /// The test that keeps hidden boxes from drawing, as [`hide_of`] builds
    /// it.
    hide: Option<BoxHide>,

    sky: Color,

    /// The scene's sky. `None` for a scene with no sky.
    view_sky: Option<ViewSky>,

    /// The placements the view can move, for a scene with movers.
    movers: Option<ViewMovers>,

    /// The first of the draw's parts that draw a hit at its own depth.
    hit_first: usize,

    /// The refill of the shadows the movers cast and take, unless the
    /// options leave them out.
    mover_fill: Option<MoverFill>,

    /// `None` when the TLAS holds no mover.
    mover_tlas: Option<MoverTlas>,

    /// The device that grows the movers' room.
    device: Device,

    lit_seconds: f64,

    lit_cells: u64,
}

/// What draws one pair of a [`BoxView`]'s eyes. Each pair sorts its boxes
/// at the detail its pixels take.
struct EyePair {
    boxes: BoxDraw,

    /// What settles each frame, for a view that keeps a history.
    history: Option<ViewHistory>,

    /// What makes the halo, for a scene that blooms.
    glow: Option<Glow>,

    sorter: BoxSorter,

    /// The pair's detail in multiples of the view's, which counts the finest
    /// pixels among the view's pairs.
    detail: f64,

    /// `box_view.wgsl`'s `Frame`. A frame rewrites its texel and its eyes.
    frame: Buffer,

    /// `box_sky.wgsl`'s `SkyView`, which each frame rewrites. `None` for a
    /// scene with no sky.
    sky_view: Option<Buffer>,

    /// Each eye's [`Place`] for each placement, the first eye's first.
    places: Buffer,

    /// What `places` holds.
    place_values: Vec<Place>,

    /// The last deal's boxes, kept for their room and for a view with
    /// movers.
    dealt: Vec<BoxWords>,

    /// For a view with movers, each sorted marched box with its place among
    /// the last deal's boxes, in order. A box can take two places.
    marched_at: Vec<(UsizeId<BViewBox>, u32)>,

    /// The sorted marched boxes the pair leaves out of the last deal's
    /// because they draw with the movers, in order.
    blanked: Vec<UsizeId<BViewBox>>,
}

/// What a scene that blooms draws before a frame's passes.
struct Glow {
    bloom: BoxBloom,

    /// The boxes whose fragments can meet an emission over the threshold,
    /// drawn through the bloom source's module.
    boxes: BoxDraw,

    /// The depth the boxes draw with, at the source's size.
    depth: TextureView,

    /// How far the halo reaches past what glows, as a part of the shorter
    /// side of the pixels the boxes draw at.
    reach: f64,
}

impl BoxView {
    /// A mirror ray runs to where what it meets would show by this share
    /// of its face's light. A face that reflects less casts none.
    pub const MIRROR_CUT: f32 = 1.0 / 64.0;

    /// The least cells a mirror ray reaches. A face whose ray would end
    /// sooner casts none because what the ray meets shows too faintly.
    pub const MIRROR_REACH: f32 = 2.0;

    /// The format of the depth a pass that draws the view clears to zero.
    pub const DEPTH: TextureFormat = BoxDraw::DEPTH;

    /// Whether a view on `device` draws the surfaces between materials that
    /// pass light. A [`TileScene`] keeps those surfaces for such a view.
    pub fn draws_glass(device: &Device) -> bool {
        device.features().contains(Features::DUAL_SOURCE_BLENDING)
    }

    /// Builds the view of `tiles` under `bloom` and fills the sun's corner
    /// shadows. Each pair of eyes draws to a two-layer target of `format`
    /// whose width and height are `size`.
    ///
    /// Errors if the scene keeps glass the device cannot draw, if the
    /// turn slack is not a number of 0 or more, and as
    /// [`ViewHistory::scene_size`], `ViewPages::new`, and `lit_buffers` do.
    pub fn new(
        gpu: &Gpu,
        tiles: &TileScene,
        bloom: RenderBloom,
        format: TextureFormat,
        size: [u32; 2],
        options: &ViewOptions,
    ) -> Result<Self> {
        Self::of_parts(gpu, tiles, bloom, format, size, options, &mut BuiltParts)
    }

    /// Builds the view as [`new`](Self::new) does, with the lit words and
    /// the quads that `parts` gives. Errors as `new` does, and as `parts`
    /// does.
    pub(crate) fn of_parts(
        gpu: &Gpu,
        tiles: &TileScene,
        bloom: RenderBloom,
        format: TextureFormat,
        size: [u32; 2],
        options: &ViewOptions,
        parts: &mut dyn ViewParts,
    ) -> Result<Self> {
        let Gpu { device, queue, .. } = gpu;
        let cache = gpu.pipelines.as_ref().map(SavedPipelines::cache);

        if tiles.glass && !Self::draws_glass(device) {
            return Err(Error::Glass);
        }

        let turn = options.turn_slack;

        if !(turn.is_finite() && turn >= 0.0) {
            return Err(Error::TurnSlack { turn });
        }

        let drawn = match options.history {
            Some(part) => ViewHistory::scene_size(size, part)?,
            None => size,
        };

        let page_bytes = options
            .page_bytes
            .unwrap_or(device.limits().max_storage_buffer_binding_size);
        let objects = &tiles.objects;
        let object_of =
            |placed: &PlacedBox| tiles.placements[placed.placement.to_usize_id()].object;

        // A mover's boxes draw apart from the sorted ones.
        let mut moving = vec![false; tiles.placements.len()];

        for &placement in &tiles.movers {
            moving[placement.to_usize()] = true;
        }

        let moves = |placed: &PlacedBox| moving[placed.placement.to_usize_id().to_usize()];

        let (moving_marched, marched): (Vec<_>, Vec<_>) =
            PlacedBox::list(tiles, |object| &object.masks.boxes)
                .into_iter()
                .partition(moves);

        let (moving_solid, solid): (Vec<_>, Vec<_>) =
            PlacedBox::list(tiles, |object| &object.masks.solids)
                .into_iter()
                .partition(moves);

        let glass = PlacedBox::list(tiles, |object| &object.glass.boxes);
        let movers = !tiles.movers.is_empty();

        if movers && tiles.coarser {
            return Err(Error::MovingCopies);
        }

        if movers && tiles.opaque.contains(&false) {
            return Err(Error::MovingGlass);
        }

        let glows = bloom.strength > 0.0
            && tiles.materials.iter().any(|material| {
                let emission = material.emissive_color * material.emissive_strength;

                emission.red.max(emission.green).max(emission.blue) > bloom.threshold
            });

        if movers && glows {
            return Err(Error::MovingBloom);
        }

        let threshold = glows.then_some(bloom.threshold as f32);
        let reach = REACH_SIGMAS * bloom.radius;

        let traced = device.features().contains(Features::EXPERIMENTAL_RAY_QUERY);
        let mut materials = ViewMaterials::new(tiles);

        let traits: Vec<IdVec<BObjectTile, TileTraits>> = (objects.iter())
            .map(|object| {
                let of = |tile: &MaskTile| {
                    let ids = object.masks.palette(tile.offset);
                    let reaches = |&id: &u32| materials.mirror_reach(id, traced) > 0.0;

                    // Coarser copies cast no mirror ray because a ray
                    // traces the object's quads.
                    let mirror = object.span == 1 && ids.iter().any(reaches);

                    let glow = threshold.is_some_and(|threshold| {
                        (ids.iter()).any(|&id| materials.emits_over(id, threshold))
                    });

                    TileTraits {
                        material: materials.run(ids),
                        mirror,
                        glow,
                    }
                };

                IdVec::from_vec(object.masks.tiles.iter().map(of).collect())
            })
            .collect();

        let traits = IdVec::<BTileObject, _>::from_vec(traits);

        let traits_of = |placed: &PlacedBox| traits[object_of(placed)][placed.tile];
        // The boxes an eye can stand in take the mirror's module wherever
        // the scene holds a mirror. Every box a marched box crosses is a
        // marched or solid box too.
        let mirrors = (marched.iter().chain(&solid))
            .chain(moving_marched.iter().chain(&moving_solid))
            .any(|placed| traits_of(placed).mirror);

        // A word for each traced quad: its material's place in `materials`
        // above its face in the low 3 bits.
        let mut quad_words: Vec<u32> = Vec::new();

        // Any quad can hide a glowing hit from the bloom source's ray to the
        // eye. A mirror ray alone meets only the quads within its reach.
        let tlas = if mirrors || traced && glows {
            let reach = |id: u32| f64::from(materials.mirror_reach(id, traced));
            let reach: Option<&dyn Fn(u32) -> f64> = if glows { None } else { Some(&reach) };

            let quads = parts.quads(tiles, reach)?;

            for object in &quads {
                for (&id, &face) in object.materials.iter().zip(&object.faces) {
                    quad_words.push(materials.single(id) << 3 | face);
                }
            }

            Some(quad_tlas(device, queue, quads, &tiles.placements))
        } else {
            None
        };

        let crossers = PlacedBox::crossers(&marched, &solid);

        // The box a crosser's entry holds.
        let crossed = |crosser: &BoxCrosser| {
            let entry = (crosser.entry & !BoxCrosser::SOLID) as usize;

            match entry.checked_sub(marched.len()) {
                Some(entry) => &solid[entry],
                None => &marched[entry],
            }
        };

        let lights =
            ViewLights::new(&tiles.lights)?.shaded(options.lamp_shading, &options.lamp_shadings)?;
        let toward = lights.shadow;

        if !lights.lamps.is_empty() && !tiles.movers.is_empty() {
            return Err(Error::MovingLamps);
        }

        let view_sky = (tiles.sky.as_ref())
            .map(|(sky, rotations)| ViewSky::new(device, queue.ungated(), sky, rotations));

        // The sun's light takes a tint where a material passes light.
        let tinted = toward.is_some() && tiles.opaque.contains(&false);

        let crossing = (marched.iter().zip(&crossers)).flat_map(|(placed, entries)| {
            (entries.iter()).map(|entry| [object_of(placed), object_of(crossed(entry))])
        });

        let pages = ViewPages::new(tiles, crossing, page_bytes, tinted)?;

        let (bits, starts) = pages.bits(device, tiles);
        let heads = if lights.lamps.is_empty() {
            0
        } else {
            LampLayout::HEADS
        };

        let mut layout = LitLayout::new(tiles, &pages, tinted, heads);

        if !lights.lamps.is_empty() {
            let lamps = LampLayout::new(tiles, &layout, &lights.lamps, options.tile_lights)?;

            layout.lamps = Some(lamps);
        }

        let started = Instant::now();
        let lit = parts.lit(gpu, tiles, &layout, toward)?;

        if let Some(lamps) = &layout.lamps {
            lamps.write(gpu, tiles, &lights.lamps, &lit)?;
        }

        let lit_seconds = started.elapsed().as_secs_f64();

        let mover_fill = toward
            .filter(|_| movers && options.mover_shadows)
            .map(|toward| {
                let cache = gpu.pipelines.as_ref().map(SavedPipelines::cache);

                // The map holds the still boxes that span one cell of their
                // objects, as the movers' boxes do.
                let still_map = StillMap::new(toward, &marched, &solid, 1);

                MoverFill::new(device, cache, tiles, &layout, &lit, toward, &still_map)
            });

        let page_of = |placed: &PlacedBox| pages.of[object_of(placed)];

        // A box's words. Words 10 and 11 hold the tile's first material and
        // its first lit word, which the fragments then read with no load.
        let words_of = |placed: &PlacedBox, more: [u32; 2]| {
            let object = object_of(placed);
            let masks = &objects[object].masks;
            let tile = masks.tiles[placed.tile].offset;
            let mut words = placed.words(starts[object] + tile, more);

            words.material = traits_of(placed).material;
            words.lit = layout.tile_first(tiles, placed.placement.to_usize_id(), placed.tile);

            words
        };

        let mut crosser_list: Vec<BoxCrosser> = Vec::new();
        let mut marched_boxes = ViewBoxes::default();
        let mut solid_boxes = ViewBoxes::default();
        let mut glass_boxes = ViewBoxes::default();

        for (placed, entries) in marched.iter().zip(&crossers) {
            let span = [to_word(crosser_list.len()), to_word(entries.len())];

            crosser_list.extend(entries);

            // A marched box's fragment can also shade a hit in a box it
            // crosses.
            let shaded = || (entries.iter().map(crossed)).chain([placed]).map(traits_of);

            let mirror = shaded().any(|traits| traits.mirror);
            let glow = shaded().any(|traits| traits.glow);

            marched_boxes.push(
                placed,
                words_of(placed, span),
                page_of(placed),
                mirror,
                glow,
            );
        }

        for placed in &solid {
            let TileTraits { mirror, glow, .. } = traits_of(placed);

            solid_boxes.push(
                placed,
                words_of(placed, [0, 0]),
                page_of(placed),
                mirror,
                glow,
            );
        }

        for placed in &glass {
            let object = object_of(placed);
            let tile = &objects[object].glass.tiles[placed.tile];

            // An object's glass words follow its mask words.
            let first = starts[object] + to_word(objects[object].masks.words.len());

            // The box around the tile's surfaces, 4 bits an axis: its low
            // cell in the tile, then its high cell.
            let (low, high) = tile.surfaces;
            let [x, y, z] = (low % 16).to_array();
            let [far_x, far_y, far_z] = ((high - 1) % 16).to_array();
            let surfaces = x | y << 4 | z << 8 | far_x << 12 | far_y << 16 | far_z << 20;
            let mut words = placed.words(first + tile.offset, [surfaces, 0]);

            // Word 11 holds the first of the tile's words in `lit`.
            words.lit = layout.glass[placed.placement.to_usize_id()][placed.tile];

            glass_boxes.push(placed, words, page_of(placed), false, false);
        }

        let mover_box = |placed: &PlacedBox| MoverBox {
            built: placed.clone(),
            now: placed.clone(),
            words: words_of(placed, [0, 0]),
            page: page_of(placed),
            mirror: traits_of(placed).mirror,
            stray: (placed.high - placed.low).element_product() < TileMasks::SLAB_CELLS,
        };

        let moving_marched: Vec<_> = moving_marched.iter().map(mover_box).collect();
        let moving_solid: Vec<_> = moving_solid.iter().map(mover_box).collect();

        let view_movers = movers.then(|| {
            let fixed = SortedBoxes {
                marched: marched.clone(),
                words: marched_boxes.words.as_vec().clone(),
                crossed: crossers.iter().map(|entries| !entries.is_empty()).collect(),
                pages: marched_boxes.page.as_vec().clone(),
                mirrors: marched_boxes.mirror.as_vec().clone(),
            };

            let placements = (tiles.movers.iter())
                .map(|&placement| {
                    let object = tiles.placements[placement].object;

                    (placement, tiles.objects[object].shift.as_dvec3())
                })
                .collect();

            ViewMovers::new(placements, moving_marched, moving_solid, fixed)
        });

        let crossing: Vec<bool> = crossers.iter().map(|entries| !entries.is_empty()).collect();
        let crossing = IdVec::<BViewBox, _>::from_vec(crossing);

        let stray: Vec<bool> = solid
            .iter()
            .map(|placed| (placed.high - placed.low).element_product() < TileMasks::SLAB_CELLS)
            .collect();
        let stray = IdVec::<BViewBox, _>::from_vec(stray);
        let hide = hide_of(tiles, [(&marched, &marched_boxes), (&solid, &solid_boxes)]);
        let detail = DetailTree::new(tiles, [&marched, &solid, &glass]);

        let init = |label, contents: &[u8], usage| {
            device.create_buffer_init(&BufferInitDescriptor {
                label: Some(label),
                contents,
                usage,
            })
        };

        let material_list = init(
            "view materials",
            bytemuck::cast_slice(&materials.finish()),
            BufferUsages::STORAGE,
        );

        // `box_view.wgsl`'s `boxes`: the marched boxes, then the solid ones,
        // then the movers' marched and solid boxes.
        let mover_words =
            |boxes: &[MoverBox]| boxes.iter().map(|mover| mover.words).collect::<Vec<_>>();

        let box_words = [
            marched_boxes.words.as_slice(),
            solid_boxes.words.as_slice(),
            &(view_movers.as_ref()).map_or(Vec::new(), |movers| mover_words(movers.marched())),
            &(view_movers.as_ref()).map_or(Vec::new(), |movers| mover_words(movers.solid())),
        ]
        .concat();

        let quad_list = storage_words(device, "view quads", &quad_words, 1);
        let box_list = storage_words(device, "view boxes", bytemuck::cast_slice(&box_words), 12);

        let crosser_list = bytemuck::cast_slice(&crosser_list);
        let crosser_list = storage_words(device, "view crossers", crosser_list, 8);

        let placements: Vec<_> = (tiles.placements.iter())
            .map(|&TilePlacement { transform, .. }| {
                let grid_to_world = TyMatrix4x4F64::from_scale_rotation_translation(
                    transform.scale,
                    transform.rotation,
                    transform.position,
                );

                (transform, grid_to_world)
            })
            .collect();

        let widest = (placements.iter())
            .map(|(transform, _)| transform.scale.abs().max_element())
            .fold(0.0, f64::max);

        // A history's depth codes span the scene from a part of its finest
        // cell.
        let codes = options.history.map(|_| {
            let finest = (placements.iter())
                .map(|(transform, _)| transform.scale.abs().min_element())
                .fold(widest, f64::min);

            let corners = [&marched_boxes, &solid_boxes, &glass_boxes]
                .into_iter()
                .flat_map(|boxes| boxes.bounds.iter())
                .flat_map(|bounds| [&bounds[..3], &bounds[3..]])
                .map(|corner| {
                    TyVector3F64::from_array([0, 1, 2].map(|axis| f64::from(corner[axis])))
                });

            let (low, high) = bounds_around(corners);

            ViewHistory::codes(finest, (high - low).length())
        });

        // Each eye takes a place for each placement.
        let place_values: Vec<_> = (placements.iter().chain(&placements))
            .map(|(transform, _)| Place::new(transform))
            .collect();

        // SAFETY: a fragment reads only within a tile's words because each
        // step keeps its cell inside the tile's box. Its loop ends within the
        // box's extent. A cell's place among its tile's record cells ends
        // within the tile's spare records. Its record then lies in the tile's
        // words, and its word in `lit` lies within that buffer's spare words.
        // That word's material is under 256 and indexes `materials` within
        // that buffer's spare values. A box's entries in `crossers` index
        // `boxes`. The stages index `places` by an eye and a box's placement.
        let module = |traced, source: Option<f32>, glass| unsafe {
            device.create_shader_module_trusted(
                ShaderModuleDescriptor {
                    label: Some(if traced {
                        "box view mirrors"
                    } else {
                        "box view"
                    }),
                    source: ShaderSource::Wgsl(
                        box_view_shader(
                            traced,
                            threshold,
                            source,
                            glass,
                            ShaderLights {
                                tints: layout.tints.unwrap_or(0),
                                lamps: layout.lamps.as_ref().map_or(0, |lamps| lamps.start),
                                baked: lights.lamps.iter().any(|(_, lamp)| lamp.baked),
                                per_pixel: lights.lamps.iter().any(|(_, lamp)| !lamp.baked),
                            },
                            // The bloom's source keeps no depth.
                            codes.filter(|_| source.is_none()),
                            (view_sky.as_ref()).map(|sky| (sky.kind(), sky.reflections())),
                        )
                        .into(),
                    ),
                },
                ShaderRuntimeChecks::unchecked(),
            )
        };

        // A mirror ray's query costs every fragment of its module, so only
        // the boxes that can cast one draw through it.
        let plain = module(false, None, false);
        let mirror = mirrors.then(|| module(true, None, false));
        let glassy = (!glass.is_empty()).then(|| module(false, None, true));
        let near = usize::from(mirror.is_some());
        let modules: Vec<_> = [Some(&plain), mirror.as_ref(), glassy.as_ref()]
            .into_iter()
            .flatten()
            .collect();

        let texture = |label, size, format, usage| {
            eye_texture(device, label, size, format, usage)
                .create_view(&TextureViewDescriptor::default())
        };

        // A texel no fragment reads, bound where a draw adds no halo: in a
        // scene with no bloom, and in the draw that makes the halo.
        let no_halo = texture(
            "no halo",
            [1, 1],
            BoxBloom::FORMAT,
            TextureUsages::TEXTURE_BINDING,
        );

        let bloom_sampler = device.create_sampler(&SamplerDescriptor {
            label: Some("view bloom"),
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..SamplerDescriptor::default()
        });

        let count = |flags: &[bool]| flags.iter().filter(|&&flag| flag).count();

        let part = |fragment, faces, module, room| BoxPart {
            fragment,
            faces,
            module,
            room,
            glass: false,
        };

        // A box that crosses another draws in two parts when it lies near
        // the head, so the draw has room for each such box twice.
        let mut parts = vec![
            part("held", BoxFaces::Held, near, count(crossing.as_slice())),
            part("inside", BoxFaces::NearBack, near, 0),
            part("solid", BoxFaces::Front, 0, solid.len()),
            part("solid", BoxFaces::Front, near, 0),
            part("front", BoxFaces::Front, 0, marched.len()),
            part("front", BoxFaces::Front, near, 0),
            part("solid", BoxFaces::Front, 0, 0),
            part("solid", BoxFaces::Front, near, 0),
            part("crossed", BoxFaces::Front, 0, 0),
            part("crossed", BoxFaces::Front, near, 0),
        ];

        // Glass draws last. A box near the head draws in both parts, and
        // each eye takes the one that fits it.
        if glassy.is_some() {
            parts.extend(
                [("glass", BoxFaces::Front), ("glass_held", BoxFaces::Held)].map(
                    |(fragment, faces)| BoxPart {
                        fragment,
                        faces,
                        module: modules.len() - 1,
                        room: glass.len(),
                        glass: true,
                    },
                ),
            );
        }

        // A view with movers adds the parts that write their hits' depth.
        let hit_first = parts.len();

        if movers {
            for (fragment, kind) in HIT_PARTS {
                let faces = match kind {
                    BoxOrder::HELD => BoxFaces::Held,
                    BoxOrder::INSIDE => BoxFaces::NearBack,
                    _ => BoxFaces::Front,
                };

                parts.extend([part(fragment, faces, 0, 0), part(fragment, faces, near, 0)]);
            }
        }

        let storage = BufferBindingType::Storage { read_only: true };
        let both = ShaderStages::VERTEX | ShaderStages::FRAGMENT;

        let glow_crossed = (crossing.iter().zip(&marched_boxes.glow))
            .filter(|&(&crosses, &glows)| crosses && glows)
            .count();

        let glow_parts = [
            part("held", BoxFaces::Held, 0, glow_crossed),
            part("inside", BoxFaces::NearBack, 0, 0),
            part(
                "solid",
                BoxFaces::Front,
                0,
                count(solid_boxes.glow.as_slice()),
            ),
            part(
                "front",
                BoxFaces::Front,
                0,
                count(marched_boxes.glow.as_slice()),
            ),
            part("crossed", BoxFaces::Front, 0, 0),
        ];

        let lists = Arc::new(BoxLists {
            marched: marched_boxes,
            solid: solid_boxes,
            glass: glass_boxes,
            crossing,
            stray,
            detail,
            pages: pages.count,
            glows,
        });

        // Each pair of eyes reads a frame and places of its own and draws
        // its own boxes. The eyes leave a hole where an inset draws. A pair
        // after the first draws through the first's pipelines.
        let pair = |holed: bool, detail: f64, first: Option<&EyePair>| {
            let frame = init(
                "view frame",
                bytemuck::bytes_of(&Frame::new(&lights, tiles.placements.len(), drawn)),
                BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            );

            let places = device.create_buffer(&BufferDescriptor {
                label: Some("view places"),
                size: (place_values.len().max(2) * size_of::<Place>()) as u64,
                usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });

            // The first pair's glow, in a view that glows.
            let first_glow = (first.filter(|_| glows)).map(|first| {
                first
                    .glow
                    .as_ref()
                    .expect("each pair of a view that glows has a glow")
            });

            let blur = glows.then(|| match first_glow {
                Some(glow) => glow.bloom.share(device, drawn, bloom),
                None => BoxBloom::new(device, cache, drawn, bloom),
            });
            let halo = blur.as_ref().map_or(&no_halo, BoxBloom::halo).clone();
            let sky_view = view_sky.as_ref().map(|_| ViewSky::view_buffer(device));
            let sky = (sky_view.as_ref()).zip(view_sky.as_ref());

            // Each page binds its tiles' words and its lit words.
            let buffers: Vec<_> = (bits.iter().zip(&lit))
                .map(|(bits, lit)| {
                    [
                        (both, BufferBindingType::Uniform, &frame),
                        (both, storage, &places),
                        (ShaderStages::FRAGMENT, storage, bits),
                        (ShaderStages::FRAGMENT, storage, &material_list),
                        (ShaderStages::FRAGMENT, storage, &box_list),
                        (ShaderStages::FRAGMENT, storage, &crosser_list),
                        (both, storage, lit),
                        (ShaderStages::FRAGMENT, storage, &quad_list),
                    ]
                })
                .collect();

            let bindings = |halo| -> Vec<_> {
                (buffers.iter())
                    .map(|buffers| BoxBindings {
                        buffers,
                        sampled: Some((halo, &bloom_sampler)),
                        tlas: tlas.as_ref().map(TlasBuild::tlas),
                        sky,
                    })
                    .collect()
            };

            let mut boxes = match first {
                Some(first) => first.boxes.share(device, &bindings(&halo)),

                None => {
                    let mut boxes =
                        BoxDraw::new(device, cache, &modules, format, &parts, &bindings(&halo));

                    // A history's settle draws the sky wherever no box drew,
                    // so its scene needs the sky behind glass alone.
                    match (&view_sky, codes) {
                        (Some(_), Some(_)) => boxes.backdrop_behind_glass(
                            device,
                            cache,
                            &plain,
                            "sky_behind_glass",
                            format,
                        ),

                        (Some(_), None) => boxes.backdrop(
                            device,
                            cache,
                            &plain,
                            "place_sky",
                            "sky_backdrop",
                            format,
                        ),

                        (None, _) => {}
                    }

                    boxes
                }
            };

            if holed {
                boxes.hole(device, cache, &plain, format);
            }

            let glow = blur.map(|bloom| {
                let glowing = match first_glow {
                    Some(glow) => glow.boxes.share(device, &bindings(&no_halo)),

                    None => {
                        boxes.cover(device, cache, &plain, "place_sky", "sky_halo", format);

                        // The source's ray needs the ray queries the TLAS came
                        // with.
                        let source = module(tlas.is_some(), Some(bloom.scale() as f32), false);

                        BoxDraw::new(
                            device,
                            cache,
                            &[&source],
                            BoxBloom::FORMAT,
                            &glow_parts,
                            &bindings(&no_halo),
                        )
                    }
                };

                let half = drawn.map(|side| side.div_ceil(2));

                Glow {
                    boxes: glowing,
                    depth: texture(
                        "glow depth",
                        half,
                        Self::DEPTH,
                        TextureUsages::RENDER_ATTACHMENT,
                    ),
                    reach,
                    bloom,
                }
            });

            let history_sky = sky.map(|(view, sky)| (view, sky, glows.then_some(&halo)));

            let history = match first {
                Some(first) => (first.history.as_ref())
                    .map(|history| history.share(device, size, drawn, history_sky)),

                None => codes.map(|codes| {
                    ViewHistory::new(device, cache, format, size, drawn, codes, history_sky)
                }),
            };

            EyePair {
                boxes,
                history,
                glow,
                sorter: BoxSorter::new(Arc::clone(&lists)),
                detail,
                frame,
                sky_view,
                places,
                place_values: place_values.clone(),
                dealt: Vec::new(),
                marched_at: Vec::new(),
                blanked: Vec::new(),
            }
        };

        let pairs = if options.insets {
            let eyes = pair(true, options.eyes_detail, None);
            let inset = pair(false, 1.0, Some(&eyes));

            vec![eyes, inset]
        } else {
            vec![pair(false, 1.0, None)]
        };

        let mover_tlas = match tlas {
            Some(tlas) => {
                let slots: Vec<_> = (tiles.movers.iter())
                    .filter_map(|&placement| Some((placement, tlas.slot(placement)?)))
                    .collect();

                let tlas = tlas.finish(device, queue)?;

                (!slots.is_empty()).then(|| MoverTlas::new(tlas, slots))
            }

            None => None,
        };

        let [red, green, blue] = [lights.sky.red, lights.sky.green, lights.sky.blue];
        let above = tonemap(TyLinSrgbF32::new(red as f32, green as f32, blue as f32));

        Ok(BoxView {
            pairs,
            lists,
            finest: options.detail,
            turn: turn as f32,
            format,
            size,
            drawn,
            placements,
            reach: REACH * widest,
            hide,
            sky: Color {
                r: f64::from(above.red),
                g: f64::from(above.green),
                b: f64::from(above.blue),
                a: 1.0,
            },
            view_sky,
            movers: view_movers,
            hit_first,
            mover_fill,
            mover_tlas,
            device: device.clone(),
            lit_seconds,
            lit_cells: (layout.cells.iter()).map(|&cells| u64::from(cells)).sum(),
        })
    }

    /// The format of the target the view draws to.
    pub fn format(&self) -> TextureFormat {
        self.format
    }

    /// The width and height of the target the view draws to.
    pub fn size(&self) -> [u32; 2] {
        self.size
    }

    /// The seconds the view's build spent on its lit words: the sun's fill,
    /// or a baked file's read.
    pub fn lit_seconds(&self) -> f64 {
        self.lit_seconds
    }

    /// How many cells the view's lit words hold. Each cell takes one word.
    pub fn lit_cells(&self) -> u64 {
        self.lit_cells
    }

    /// Whether the view keeps a history.
    pub fn keeps_history(&self) -> bool {
        self.pairs[0].history.is_some()
    }

    /// The color a pass that draws the view clears its target to: the
    /// hemisphere's light from above, tonemapped.
    pub fn sky(&self) -> Color {
        self.sky
    }

    /// Sets the part of the target's width and height the next frames'
    /// boxes draw at. The history fills the rest of the target as it does
    /// for the part the view was built with.
    ///
    /// Errors as [`ViewHistory::scene_size`] does, if the part is over the
    /// one the view was built with, and if a view with no history gets a
    /// part under 1.
    pub fn draw_at(&mut self, part: f64) -> Result<()> {
        let drawn = ViewHistory::scene_size(self.size, part)?;
        let history = self.pairs[0].history.as_ref();
        let room = history.map_or(self.size, ViewHistory::room);

        if drawn[0] > room[0] || drawn[1] > room[1] || (history.is_none() && drawn != room) {
            return Err(Error::DrawnPart { part });
        }

        for pair in &mut self.pairs {
            if let Some(history) = &mut pair.history {
                history.draw_at(drawn);
            }

            // A frame that fills its target draws with no viewport.
            pair.boxes.draw_within((drawn != room).then_some(drawn));
        }

        self.drawn = drawn;

        Ok(())
    }

    /// Sets the fewest pixels one of an object's cells spans before a
    /// coarser copy's cells draw in its place, as [`ViewOptions::detail`]
    /// does. The boxes follow once their next sort lands. Errors unless
    /// the detail is a number of 0 or more.
    pub fn merge_under(&mut self, detail: f64) -> Result<()> {
        if !(detail.is_finite() && detail >= 0.0) {
            return Err(Error::MergedDetail { detail });
        }

        self.finest = detail;

        Ok(())
    }

    /// Moves the placement `mover` marks to `transform`, a transform of its
    /// object as a scene's placement holds it. The next
    /// [`prepare`](Self::prepare) draws it there. Panics unless the scene
    /// the view drew from marked `mover`.
    pub fn move_to(&mut self, mover: TileMover, transform: TyTransformF64) {
        let movers = self
            .movers
            .as_mut()
            .expect("the view's scene marked the mover");
        let (placement, shift) = movers.placements[mover.index];

        // The grid starts `shift` before the object's origin.
        let position = transform.transform_point(-shift);
        let transform = TyTransformF64::new(position, transform.rotation, transform.scale);
        let grid_to_world = TyMatrix4x4F64::from_scale_rotation_translation(
            transform.scale,
            transform.rotation,
            transform.position,
        );

        let count = self.placements.len();
        let axes = Place::new(&transform).axes;

        self.placements[placement.to_usize()] = (transform, grid_to_world);
        movers.moved = true;

        for pair in &mut self.pairs {
            for eye in 0..2 {
                pair.place_values[eye * count + placement.to_usize()].axes = axes;
            }
        }
    }

    /// Readies the next draw for `pairs`, a pair of eyes for each pair the
    /// view draws, left then right. A headset meter spans `scale` scene
    /// meters. Panics unless the view draws as many pairs.
    pub fn prepare(&mut self, queue: &Queue, pairs: &[[ViewEye; 2]], scale: f64) {
        assert_eq!(
            pairs.len(),
            self.pairs.len(),
            "a view takes a pair of eyes for each pair it draws"
        );

        // The widest angle a pixel spans on an eye's axis where `size`
        // pixels span the target. A clip matrix's first two rows scale by
        // two over the tangents the target spans.
        let pixel = |eyes: &[ViewEye; 2], size: [u32; 2]| {
            eyes.iter()
                .flat_map(|eye| {
                    let clip = eye.world_to_clip.to_cols_array();

                    [0, 1].map(|row| {
                        let scale: f64 = (0..3).map(|column| clip[column * 4 + row].powi(2)).sum();

                        2.0 / (scale.sqrt() * f64::from(size[row]))
                    })
                })
                .fold(0.0, f64::max)
        };

        // The pairs share the eyes' positions.
        let eyes = &pairs[0];

        let head = ((eyes[0].position + eyes[1].position) / 2.0)
            .as_vec3()
            .to_array();
        let reach = ((eyes[0].position - eyes[1].position).length() / 2.0 + self.reach) as f32;
        let slack = (SLACK * scale) as f32;
        let mut sorted = Vec::with_capacity(pairs.len());

        // Each pair picks its copies by the finest pixels any pair draws.
        let finest_pixel = (pairs.iter())
            .map(|eyes| pixel(eyes, self.size))
            .fold(f64::INFINITY, f64::min);

        for (pair, eyes) in self.pairs.iter_mut().zip(pairs) {
            // A history shifts the eyes the boxes draw through.
            let shift = (pair.history.as_mut()).map_or(TyMatrix4x4F64::IDENTITY, |history| {
                history.prepare(queue, eyes)
            });

            let each = eyes.iter().flat_map(|eye| {
                self.placements
                    .iter()
                    .map(move |placement| (eye, placement))
            });

            for (place, (eye, (transform, grid_to_world))) in pair.place_values.iter_mut().zip(each)
            {
                let clip = shift * eye.world_to_clip * *grid_to_world;
                let ray = grid_point(transform, eye.position).extend(REACH);

                place.clip = clip.to_cols_array().map(narrow);
                place.ray = ray.to_array().map(narrow);
            }

            queue.write_buffer(&pair.places, 0, bytemuck::cast_slice(&pair.place_values));

            if let (Some(sky), Some(view)) = (&self.view_sky, &pair.sky_view) {
                sky.write(queue, view, eyes, shift);
            }

            let positions = eyes.map(|eye| eye.position.as_vec3().extend(0.0).to_array());
            let eyes_at = offset_of!(Frame, eyes) as u64;
            let texel_at = offset_of!(Frame, texel) as u64;

            queue.write_buffer(&pair.frame, eyes_at, bytemuck::cast_slice(&positions));
            queue.write_buffer(
                &pair.frame,
                texel_at,
                bytemuck::bytes_of(&texel(self.drawn)),
            );

            // A cell a distance away spans a pixel where its side takes the
            // pixel's angle of the distance. The detail counts the target's
            // pixels, which a history fills from a smaller scene.
            let finest = (self.finest * pair.detail * finest_pixel) as f32;
            let fields = eyes.map(|eye| EyeField::new(&eye));
            let changed = (pair.sorter).follow(head, reach, slack, finest, &fields, self.turn);

            // The glowing boxes take the order's parts for the halo's draw.
            if changed && let Some(glow) = &mut pair.glow {
                let order = pair.sorter.order();

                glow.boxes.rewrite(queue, &order.glow, &order.glow_runs);
            }

            sorted.push(changed);
        }

        let mut hidden = false;

        if let Some(hide) = &mut self.hide {
            let positions = [eyes[0].position, eyes[1].position];

            // The shadows hold while the orders do.
            if sorted.contains(&true) {
                hide.aim((positions[0] + positions[1]) / 2.0);
            }

            // The widest pixel among the pairs keeps the most of a box.
            let widest = (pairs.iter())
                .map(|eyes| pixel(eyes, self.drawn))
                .fold(0.0, f64::max);

            hidden = hide.test(positions, widest * KEPT);
        }

        // The eyes leave a hole where the inset draws in their place.
        if let [eyes, insets] = pairs {
            let holes = [0, 1].map(|eye| hole_of(&eyes[eye], &insets[eye]));
            let holes_at = offset_of!(Frame, holes) as u64;

            queue.write_buffer(&self.pairs[0].frame, holes_at, bytemuck::cast_slice(&holes));
        }

        if let Some(movers) = &mut self.movers {
            let head = (eyes[0].position + eyes[1].position) / 2.0;

            if let Some(fill) = &mut self.mover_fill {
                let eyes = [eyes[0].position, eyes[1].position];

                fill.update(&self.device, queue, &self.placements, movers.moved, eyes);
            }

            if let Some(tlas) = &mut self.mover_tlas {
                tlas.update(&self.placements, movers.moved);
            }

            movers.update(
                &self.placements,
                head,
                f64::from(reach + slack),
                self.hit_first,
            );
        }

        for (pair, changed) in self.pairs.iter_mut().zip(sorted) {
            let movers = self.movers.as_ref();

            if changed || hidden {
                deal(pair, self.hide.as_ref(), movers.is_some(), queue);
            }

            if let Some(movers) = movers {
                blank(pair, &movers.touched, queue);

                (pair.boxes).rewrite_moving(&self.device, queue, &movers.words, &movers.runs);
            }
        }

        for (index, eyes) in pairs.iter().enumerate() {
            if let Some(reach) = self.pairs[index].glow.as_ref().map(|glow| glow.reach) {
                let shorter = f64::from(self.drawn[0].min(self.drawn[1]));
                let pixels = self.halo_pixels(eyes, reach * shorter);

                self.pairs[index].boxes.cover_within(pixels);
            }
        }
    }

    /// Encodes a frame of the boxes [`prepare`](Self::prepare) readied over
    /// `targets`, a target for each pair of eyes, whose color the first pass
    /// clears to `clear`. A scene that blooms draws its halo's source first.
    /// A view that keeps a history draws its boxes to the history's scene
    /// and depth, then settles the frame over a target's color. Panics
    /// unless the view draws as many pairs.
    pub fn encode(&self, encoder: &mut CommandEncoder, targets: &[ViewTarget<'_>], clear: Color) {
        assert_eq!(
            targets.len(),
            self.pairs.len(),
            "a view takes a target for each pair it draws"
        );

        if let Some(fill) = &self.mover_fill {
            fill.encode(encoder);
        }

        if let Some(tlas) = &self.mover_tlas {
            tlas.encode(encoder);
        }

        for (pair, target) in self.pairs.iter().zip(targets) {
            if let Some(glow) = &pair.glow {
                let source = ViewTarget {
                    color: glow.bloom.source(),
                    depth: &glow.depth,
                };

                glow.boxes.encode(encoder, "glow", &source, Color::BLACK);
                glow.bloom.run(encoder);
            }

            let Some(history) = &pair.history else {
                pair.boxes.encode(encoder, "eyes", target, clear);

                continue;
            };

            let scene = ViewTarget {
                color: history.scene(),
                depth: history.depth(),
            };

            // A pixel no box draws holds the depth code of no hit.
            let empty = Color { a: 0.0, ..clear };

            pair.boxes.encode(encoder, "eyes", &scene, empty);
            history.settle(encoder, target.color);
        }
    }

    /// The rectangle the halo can reach for `eyes` among the pixels the
    /// boxes draw at, as its left, top, width, and height: what glows in
    /// either eye, grown by `reach` pixels. The rectangle covers every
    /// pixel where a glowing box reaches behind an eye.
    fn halo_pixels(&self, eyes: &[ViewEye; 2], reach: f64) -> [u32; 4] {
        let [width, height] = self.drawn.map(f64::from);
        let mut low = [f64::INFINITY; 2];
        let mut high = [f64::NEG_INFINITY; 2];

        let glowing = [&self.lists.solid, &self.lists.marched]
            .into_iter()
            .flat_map(|boxes| {
                boxes
                    .bounds
                    .iter()
                    .zip(&boxes.glow)
                    .filter(|&(_, &glows)| glows)
                    .map(|(bounds, _)| bounds)
            });

        let clips = eyes.map(|eye| eye.world_to_clip.to_cols_array());

        for bounds in glowing {
            for clip in &clips {
                for corner in 0..8 {
                    let [x, y, z] =
                        [0, 1, 2].map(|axis| f64::from(bounds[axis + 3 * (corner >> axis & 1)]));
                    let along = |row: usize| {
                        clip[row] * x + clip[4 + row] * y + clip[8 + row] * z + clip[12 + row]
                    };
                    let w = along(3);

                    if w <= 0.0 {
                        return [0, 0, self.drawn[0], self.drawn[1]];
                    }

                    let pixel = [
                        (along(0) / w * 0.5 + 0.5) * width,
                        (0.5 - along(1) / w * 0.5) * height,
                    ];

                    for axis in 0..2 {
                        low[axis] = low[axis].min(pixel[axis] - reach);
                        high[axis] = high[axis].max(pixel[axis] + reach);
                    }
                }
            }
        }

        let left = low[0].clamp(0.0, width).floor();
        let top = low[1].clamp(0.0, height).floor();
        let right = high[0].clamp(left, width).ceil();
        let bottom = high[1].clamp(top, height).ceil();

        [left, top, right - left, bottom - top].map(|pixels| pixels as u32)
    }
}

/// What a view's boxes hold of one of an object's tiles.
#[derive(Clone, Copy)]
struct TileTraits {
    /// The place of the tile's first material among the view's.
    material: u32,

    /// Whether a fragment of the tile can cast a mirror ray.
    mirror: bool,

    /// Whether a fragment of the tile can meet an emission that blooms.
    glow: bool,
}

/// The hole `inset` leaves in `eye`, which looks from the same point: the
/// middle [`HOLE`] of the inset's width and height across the eye, as its
/// left, bottom, right, and top from -1 to 1.
fn hole_of(eye: &ViewEye, inset: &ViewEye) -> [f32; 4] {
    let to_eye = eye.world_to_clip * inset.world_to_clip.inverse();
    let mut low = [f64::INFINITY; 2];
    let mut high = [f64::NEG_INFINITY; 2];

    // A corner of the inset one unit before the eye.
    for [x, y] in [[-1.0, -1.0], [1.0, -1.0], [-1.0, 1.0], [1.0, 1.0]] {
        let clip = to_eye * TyVector4F64::new(x, y, ViewEye::NEAR, 1.0);

        for (axis, at) in [clip.x / clip.w, clip.y / clip.w].into_iter().enumerate() {
            low[axis] = low[axis].min(at);
            high[axis] = high[axis].max(at);
        }
    }

    let middle = [0, 1].map(|axis| (low[axis] + high[axis]) / 2.0);
    let half = [0, 1].map(|axis| (high[axis] - low[axis]) / 2.0 * HOLE);

    [
        middle[0] - half[0],
        middle[1] - half[1],
        middle[0] + half[0],
        middle[1] + half[1],
    ]
    .map(narrow)
}

/// Rewrites `pair`'s boxes as its order has them, less the boxes `hide`
/// hides from the parts of front faces. A view with `movers` keeps where
/// each marched box landed for [`blank`].
fn deal(pair: &mut EyePair, hide: Option<&BoxHide>, movers: bool, queue: &Queue) {
    let order = pair.sorter.order();

    if hide.is_none() && !movers {
        pair.boxes.rewrite(queue, &order.words, &order.runs);

        return;
    }

    let mut runs = Vec::with_capacity(order.runs.len());
    let mut first = 0;

    pair.dealt.clear();
    pair.marched_at.clear();
    pair.blanked.clear();

    for run in &order.runs {
        let boxes = first..first + run.count as usize;
        let before = pair.dealt.len();
        let list = BoxLists::list_of(run.part);

        first = boxes.end;

        // The glass follows the opaque boxes, which alone have places in
        // `order.boxes`, and draws whole.
        if run.part >= BoxOrder::PARTS {
            pair.dealt.extend_from_slice(&order.words[boxes]);
            runs.push(*run);

            continue;
        }

        // The opaque parts from the stray ones on draw front faces.
        let tested = (BoxOrder::STRAY..BoxOrder::PARTS).contains(&run.part);

        let shown =
            (order.boxes[boxes.clone()].iter().zip(&order.words[boxes])).filter(|&(index, _)| {
                !hide.is_some_and(|hide| tested && hide.hides(list, index.to_usize()))
            });

        for (&index, &words) in shown {
            if movers && list == BoxLists::MARCHED {
                pair.marched_at.push((index, to_word(pair.dealt.len())));
            }

            pair.dealt.push(words);
        }

        let count = to_word(pair.dealt.len() - before);

        if count > 0 {
            runs.push(BoxRun { count, ..*run });
        }
    }

    pair.marched_at.sort_unstable();
    pair.boxes.rewrite(queue, &pair.dealt, &runs);
}

/// Leaves each marched box of `touched` out of `pair`'s boxes. A box the
/// last blank left out draws again once `touched` drops it.
fn blank(pair: &mut EyePair, touched: &[UsizeId<BViewBox>], queue: &Queue) {
    if pair.blanked == touched {
        return;
    }

    let places = |index: UsizeId<BViewBox>| {
        let first = pair.marched_at.partition_point(|&(at, _)| at < index);

        (pair.marched_at[first..].iter())
            .take_while(move |&&(at, _)| at == index)
            .map(|&(_, place)| place)
    };

    for &index in &pair.blanked {
        if touched.binary_search(&index).is_err() {
            for place in places(index) {
                pair.boxes
                    .rewrite_at(queue, place, &pair.dealt[place as usize]);
            }
        }
    }

    for &index in touched {
        if pair.blanked.binary_search(&index).is_err() {
            for place in places(index) {
                pair.boxes.rewrite_at(queue, place, &BoxWords::zeroed());
            }
        }
    }

    pair.blanked.clear();
    pair.blanked.extend_from_slice(touched);
}

/// The test that keeps hidden boxes from drawing, for a scene of
/// [`TESTED`] boxes or more with a slab to hide one. `lists` holds a view's
/// marched boxes and then its solid ones, each as placed and as sorted.
fn hide_of(tiles: &TileScene, lists: [(&Vec<PlacedBox>, &ViewBoxes); 2]) -> Option<BoxHide> {
    let boxes: usize = lists.iter().map(|(placed, _)| placed.len()).sum();

    if boxes < TESTED {
        return None;
    }

    // Each still placement's slabs in the world. An object's coarser copy
    // keeps none.
    let slabs: Vec<_> = (tiles.placements.iter().enumerate())
        .filter(|&(at, _)| !tiles.movers.contains(&UsizeId::from_usize(at)))
        .flat_map(|(_, TilePlacement { object, transform })| {
            tiles.objects[*object].slabs.iter().map(|&(low, high)| {
                box_corners(low.as_dvec3(), high.as_dvec3())
                    .map(|corner| transform.transform_point(corner))
            })
        })
        .collect();

    if slabs.is_empty() {
        return None;
    }

    // A list's boxes come a placement at a time.
    let lists = lists.map(|(placed, boxes)| {
        let runs = placed
            .chunk_by(|a, b| a.placement == b.placement)
            .map(<[PlacedBox]>::len)
            .collect();

        (boxes.bounds.as_vec().clone(), runs)
    });

    Some(BoxHide::new(slabs, lists.into()))
}

/// `box_view.wgsl`'s `Frame`.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Frame {
    /// The unit direction toward the sun.
    sun: [f32; 4],

    sunlight: [f32; 4],

    sky: [f32; 4],

    ground: [f32; 4],

    placements: u32,

    pad: u32,

    /// What a pixel spans of the width and height the boxes draw at, which
    /// a frame writes.
    texel: [f32; 2],

    /// Each eye in the world, which a frame writes.
    eyes: [[f32; 4]; 2],

    /// Each eye's hole where an inset draws in its place, as its left,
    /// bottom, right, and top across the eye from -1 to 1, which a frame
    /// writes.
    holes: [[f32; 4]; 2],
}

impl Frame {
    /// The frame of a view whose boxes draw at the width and height `size`,
    /// with zeros for its eyes.
    fn new(lights: &ViewLights, placements: usize, size: [u32; 2]) -> Self {
        let black = TyLinSrgbF64::new(0.0, 0.0, 0.0);
        let (toward, sun) = lights.sun.unwrap_or((TyVector3F64::Y, black));
        let rgb = |light: TyLinSrgbF64| [light.red, light.green, light.blue, 0.0].map(narrow);

        Frame {
            sun: toward.extend(0.0).to_array().map(narrow),
            sunlight: rgb(sun),
            sky: rgb(lights.sky),
            ground: rgb(lights.ground),
            placements: to_word(placements),
            pad: 0,
            texel: texel(size),
            eyes: [[0.0; 4]; 2],
            holes: [[0.0; 4]; 2],
        }
    }
}

/// `box_view.wgsl`'s `Place`: one eye's read of one placement.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Place {
    /// The placement's grid-to-clip matrix for the eye, which a frame
    /// writes.
    clip: [f32; 16],

    /// The eye in the grid, then the cells within which a box holds the
    /// eye, which a frame writes.
    ray: [f32; 4],

    /// Each grid axis's world direction, then the meters a cell spans along
    /// it.
    axes: [[f32; 4]; 3],
}

impl Place {
    /// The place of a placement under `transform`, with zeros where a frame
    /// writes.
    fn new(transform: &TyTransformF64) -> Self {
        let [x, y, z] = transform.scale.to_array();

        let axes = [
            (TyVector3F64::X, x),
            (TyVector3F64::Y, y),
            (TyVector3F64::Z, z),
        ];

        Place {
            clip: [0.0; 16],
            ray: [0.0; 4],
            axes: axes.map(|(axis, meters)| {
                (transform.rotation * axis)
                    .extend(meters)
                    .to_array()
                    .map(narrow)
            }),
        }
    }
}

/// `value` as a shader's float.
fn narrow(value: f64) -> f32 {
    value as f32
}

/// What a pixel spans of the width and height `size`.
fn texel(size: [u32; 2]) -> [f32; 2] {
    size.map(|side| 1.0 / side as f32)
}
