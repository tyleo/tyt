use crate::{
    BTilePlacement, FillCasters, FillScene, LitPage, TILE, TileMasks, TilePlacement, TileScene,
    bounds_around, box_corners, placed_bytes, storage_words, to_word,
};
use branded_id::UsizeId;
use ty_math::{TyTransformF64, TyVector3F64, TyVector3U32};
use voxrender::{grid_vector, quantize_direction};
use wgpu::{
    BindGroup, Buffer, BufferDescriptor, BufferUsages, ComputePipeline, Device, PipelineCache,
    Queue,
    util::{BufferInitDescriptor, DeviceExt},
};

/// The meters a caster's box grows by before the test against a tile's.
/// The margin covers the rounding of the boxes and of each grid's light.
const MARGIN: f64 = 0.01;

/// The GPU fill of a scene's corner shadows under one directional light:
/// [`LitCorners`](crate::checks::LitCorners)' words, a [`LitPage`] of the scene's
/// placements at a time.
///
/// A ray walks only the placements whose box, seen along the light, covers
/// some of its tile's and reaches as far toward the light.
///
/// A material that passes light tints the light a ray carries through it,
/// as the contract's shadow ray pays each surface. A corner is lit where
/// some light reaches it. A record cell's tint holds the mean of what
/// reaches its lit corners in each channel. A cell of such a material with a
/// surface fills as a glass cell. Its word holds the mean of what reaches
/// the corners of its surfaces from the side the light falls on.
pub struct LitFill {
    scene: FillScene,

    /// `lit_fill.wgsl`'s `Light` for each placement.
    lights: Buffer,

    /// Two axes across the light, then the light's axis.
    axes: [TyVector3F64; 3],

    /// The box around each placement's grid along [`axes`](Self::axes).
    spans: Vec<Span>,

    /// The unit direction toward the light.
    toward: TyVector3F64,

    /// Whether each placement moves.
    moving: Vec<bool>,
}

/// The low and high corners of a box along a light's axes.
type Span = (TyVector3F64, TyVector3F64);

impl LitFill {
    /// `lit_fill.wgsl`'s `NO_BASE`.
    pub const NO_BASE: u32 = u32::MAX;

    /// `lit_fill.wgsl`'s `SEEN`.
    pub const SEEN: u32 = 1;

    /// `lit_fill.wgsl`'s `MAPPED`.
    pub const MAPPED: u32 = 2;

    /// The words of `lit_fill.wgsl`'s `Fill`.
    pub const FRAME_WORDS: usize = 32;

    /// Uploads what every page's fill of `tiles` reads, for a light along
    /// the unit `toward`. Panics for a scene a baked file gave, whose
    /// objects keep no casters.
    pub fn new(
        device: &Device,
        cache: Option<&PipelineCache>,
        tiles: &TileScene,
        toward: TyVector3F64,
    ) -> Self {
        let mut lights: Vec<u8> = (tiles.placements.iter())
            .flat_map(|placement| light_bytes(&placement.transform, toward))
            .collect();

        // A binding cannot be empty.
        if lights.is_empty() {
            lights.resize(32, 0);
        }

        let across = toward.cross(if toward.x.abs() < 0.5 {
            TyVector3F64::X
        } else {
            TyVector3F64::Y
        });
        let across = across.normalize();
        let axes = [across, toward.cross(across), toward];

        let spans = (tiles.placements.iter())
            .map(|TilePlacement { object, transform }| {
                span(
                    &axes,
                    transform,
                    TyVector3U32::ZERO,
                    tiles.objects[*object].bounds,
                )
            })
            .collect();

        LitFill {
            scene: FillScene::new(device, cache, tiles),
            // A view whose placements move writes their lights.
            lights: device.create_buffer_init(&BufferInitDescriptor {
                label: Some("lit fill lights"),
                contents: &lights,
                usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
            }),
            axes,
            spans,
            toward,
            moving: (0..tiles.placements.len())
                .map(|at| tiles.movers.contains(&UsizeId::from_usize(at)))
                .collect(),
        }
    }

    /// Moves the placement at `placement` to `transform`, a transform of its
    /// grid of `bounds` cells. The fills after the commands `queue` takes
    /// next see the move.
    pub fn move_to(
        &mut self,
        queue: &Queue,
        placement: UsizeId<BTilePlacement>,
        bounds: TyVector3U32,
        transform: &TyTransformF64,
    ) {
        let at = placement.to_usize();

        let offset = (at * FillScene::PLACEMENT_BYTES + FillScene::PLACED_OFFSET) as u64;

        queue.write_buffer(&self.scene.placements, offset, &placed_bytes(transform));
        queue.write_buffer(
            &self.lights,
            (at * 32) as u64,
            &light_bytes(transform, self.toward),
        );

        self.spans[at] = span(&self.axes, transform, TyVector3U32::ZERO, bounds);
    }

    /// The box along the light's axes around each placement's grid.
    pub fn spans(&self) -> &[(TyVector3F64, TyVector3F64)] {
        &self.spans
    }

    /// The box along the light's axes around the cells from `low` to
    /// before `high` of a grid that `transform` places.
    pub fn span_of(
        &self,
        transform: &TyTransformF64,
        low: TyVector3U32,
        high: TyVector3U32,
    ) -> (TyVector3F64, TyVector3F64) {
        span(&self.axes, transform, low, high)
    }

    /// Adds to `casters` each placement of `which` that can shadow a tile
    /// whose box along the light's axes runs from `least` to `most`. A cell
    /// of the tile spans `size` of its object's cells. A caster's cells span
    /// as many of its object's. A coarser copy shadows that copy's cells
    /// alone.
    pub fn casters_of(
        &self,
        least: TyVector3F64,
        most: TyVector3F64,
        size: u32,
        which: FillCasters,
        casters: &mut Vec<u32>,
    ) {
        let kept = |caster: usize| match which {
            FillCasters::All => true,
            FillCasters::Still => !self.moving[caster],
            FillCasters::Moving => self.moving[caster],
        };

        casters.extend(
            (0u32..)
                .zip(&self.spans)
                .zip(&self.scene.sizes)
                .filter(|&((caster, &span), &cast)| {
                    kept(caster as usize) && cast == size && Self::can_shadow(span, (least, most))
                })
                .map(|((caster, _), _)| caster),
        );
    }

    /// Whether the placement at `placement` moves.
    pub fn moves(&self, placement: UsizeId<BTilePlacement>) -> bool {
        self.moving[placement.to_usize()]
    }

    /// Whether a placement whose box along the light's axes runs from
    /// `low` to `high` can shadow a tile whose box runs from `least` to
    /// `most`, as [`casters_of`](Self::casters_of) tests it.
    pub fn can_shadow(
        (low, high): (TyVector3F64, TyVector3F64),
        (least, most): (TyVector3F64, TyVector3F64),
    ) -> bool {
        let covers = (0..2)
            .all(|axis| low[axis] - MARGIN <= most[axis] && high[axis] + MARGIN >= least[axis]);

        covers && high[2] + MARGIN >= least[2]
    }

    /// The bind group of a fill over its `frame`, `tiles`, `recorded`, and
    /// `lit`, with the fill's buffers in `lit_fill.wgsl`'s other bindings. A
    /// fill whose tiles take no base words takes no `bases`.
    pub fn bind_group(
        &self,
        device: &Device,
        frame: &Buffer,
        tiles: &Buffer,
        recorded: &Buffer,
        lit: &Buffer,
        bases: Option<&Buffer>,
    ) -> BindGroup {
        (self.scene).bind_group(device, frame, &self.lights, [tiles, recorded, lit], bases)
    }

    /// The fill's pipeline.
    pub fn pipeline(&self) -> &ComputePipeline {
        &self.scene.pipeline
    }

    /// Uploads what the fill of some of `tiles`' placements reads, and
    /// makes the buffer their words fill.
    ///
    /// # Arguments
    ///
    /// 1. `tiles`: the scene the fill was built for
    /// 2. `tints`: for a scene with a material that passes light, how far
    ///    past a record cell's word its tint lies, no less than the page's
    ///    words before its tints
    /// 3. `heads`: the head words before each tile's words
    /// 4. `least`: the fewest words the buffer holds, for words a caller
    ///    lays out past the page's
    pub fn page(
        &self,
        device: &Device,
        tiles: &TileScene,
        placements: &[UsizeId<BTilePlacement>],
        tints: Option<u32>,
        heads: u32,
        least: u32,
    ) -> LitPage {
        // The words laid out so far.
        let mut words = 0;
        let mut places = Vec::new();
        let mut glass_places = Vec::new();
        let mut tile_words: Vec<u32> = Vec::new();
        let mut casters: Vec<u32> = Vec::new();
        let mut recorded: Vec<u32> = Vec::new();

        for glassy in [false, true] {
            for &index in placements {
                let TilePlacement { object, transform } = &tiles.placements[index];
                let object = &tiles.objects[*object];

                if glassy {
                    glass_places.push(words);
                } else {
                    places.push(words);
                }

                // Each tile's low corner and the indices of its cells that
                // take a word.
                let cells: Vec<(TyVector3U32, &Vec<u16>)> = if glassy {
                    (object.glass.boxes.iter().zip(&object.glass.tiles))
                        .map(|(drawn, tile)| (drawn.cells.0 / TILE * TILE, &tile.cells))
                        .collect()
                } else {
                    (object.masks.tiles.iter())
                        .map(|tile| (tile.corner, &tile.recorded))
                        .collect()
                };

                for (corner, cells) in cells {
                    let tile = u32::try_from(tile_words.len() / 12)
                        .ok()
                        .filter(|&tile| tile < 1 << 20)
                        .expect("a page's placed tiles number under 2^20");

                    let (least, most) = span(
                        &self.axes,
                        transform,
                        corner,
                        (corner + TILE).min(object.bounds),
                    );
                    let first = casters.len();

                    // The movers' refill casts the movers' shadows on
                    // still tiles.
                    let which = if self.moves(index) {
                        FillCasters::All
                    } else {
                        FillCasters::Still
                    };

                    let size = self.scene.sizes[index.to_usize()];

                    self.casters_of(least, most, size, which, &mut casters);

                    if !glassy {
                        words += heads;
                    }

                    tile_words.extend([
                        corner.x,
                        corner.y,
                        corner.z,
                        to_word(index.to_usize()),
                        to_word(first),
                        to_word(casters.len() - first),
                        words,
                        to_word(recorded.len()),
                        Self::NO_BASE,
                        0,
                        0,
                        0,
                    ]);

                    recorded.extend(cells.iter().map(|&cell| tile << 12 | u32::from(cell)));
                    words += to_word(cells.len());
                }
            }
        }

        let cells = to_word(recorded.len());
        let words = words + TileMasks::SPARE;

        assert!(
            tints.is_none_or(|tints| tints >= words),
            "a tint lies past the page's words"
        );

        let casters_at = to_word(tile_words.len());

        tile_words.extend(casters);

        let mut frame = [0; Self::FRAME_WORDS];

        frame[..4].copy_from_slice(&[cells, 0, tints.unwrap_or(0), casters_at]);

        let frame = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("lit fill frame"),
            contents: bytemuck::cast_slice(&frame),
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        });

        let tile_words = storage_words(device, "lit fill tiles", &tile_words, 8);
        let recorded = storage_words(device, "lit fill record cells", &recorded, 8);

        let lit = device.create_buffer(&BufferDescriptor {
            label: Some("lit corners"),
            size: u64::from((tints.unwrap_or(0) + words).max(least)) * 4,
            usage: BufferUsages::STORAGE | BufferUsages::COPY_SRC | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let bind_group = self.bind_group(device, &frame, &tile_words, &recorded, &lit, None);

        LitPage {
            places,
            glass_places,
            lit,
            pipeline: self.scene.pipeline.clone(),
            bind_group,
            frame,
            cells,
        }
    }
}

/// `lit_fill.wgsl`'s `Light` for a grid that `transform` places, under a
/// light along the unit `toward`.
fn light_bytes(transform: &TyTransformF64, toward: TyVector3F64) -> Vec<u8> {
    let [x, y, z] = quantize_direction(grid_vector(transform, toward));

    let fades = [TyVector3F64::X, TyVector3F64::Y, TyVector3F64::Z].map(|axis| {
        let cosine = (transform.rotation * axis).dot(toward).abs();

        (1.0 - cosine).powi(5) as f32
    });

    ([x, y, z, 0].into_iter().flat_map(i32::to_le_bytes))
        .chain(fades.into_iter().chain([0.0]).flat_map(f32::to_le_bytes))
        .collect()
}

/// The box along `axes` around the cells from `low` to before `high` of a
/// grid that `transform` places.
fn span(
    axes: &[TyVector3F64; 3],
    transform: &TyTransformF64,
    low: TyVector3U32,
    high: TyVector3U32,
) -> Span {
    bounds_around(box_corners(low.as_dvec3(), high.as_dvec3()).map(|corner| {
        let point = transform.transform_point(corner);

        TyVector3F64::from_array(axes.map(|axis| axis.dot(point)))
    }))
}
