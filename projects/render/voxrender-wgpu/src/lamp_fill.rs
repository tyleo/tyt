use crate::{
    Error, FillScene, Gpu, LampTile, LitFill, LitPage, Result, TILE, TilePlacement, TileScene,
    ViewLamp, storage_words, to_word, world_box,
};
use ty_math::{TyVector3F64, TyVector3U32};
use voxrender::{grid_point, quantize_point};
use wgpu::{
    Buffer, BufferUsages, Device, PipelineCache,
    util::{BufferInitDescriptor, DeviceExt},
};

/// The meters a caster's box grows by before the test against the box
/// around a tile and its lamp.
const MARGIN: f64 = 0.01;

/// The GPU fill of a scene's corner shadows under its point and spot
/// lights, a page's [`LampTile`]s at a time. A ray walks only the placements
/// whose box meets the box around its tile and its lamp.
pub struct LampFill {
    scene: FillScene,

    /// `lit_fill.wgsl`'s `Light` for each lamp and placement: the lamp's
    /// fixed point in the placement's grid.
    lights: Buffer,

    /// The box around each placement's grid in the world.
    boxes: Vec<(TyVector3F64, TyVector3F64)>,

    /// Each lamp's position in the world.
    positions: Vec<TyVector3F64>,
}

impl LampFill {
    /// Uploads what a fill of `tiles`' corners under `lamps` reads. Each
    /// lamp holds its index among the scene's lights. Errors if a lamp lies
    /// out of a placement's grid range. Panics for a scene a baked file
    /// gave, whose objects keep no casters.
    pub fn new(
        device: &Device,
        cache: Option<&PipelineCache>,
        tiles: &TileScene,
        lamps: &[(usize, ViewLamp)],
    ) -> Result<Self> {
        let mut lights = Vec::new();

        for &(light, lamp) in lamps {
            for TilePlacement { object, transform } in &tiles.placements {
                let bounds = tiles.objects[*object].bounds;
                let point = quantize_point(grid_point(transform, lamp.position), bounds)
                    .ok_or(Error::LampRange { light })?;

                lights.extend(point.into_iter().chain([1]).flat_map(i32::to_le_bytes));
                lights.extend([0; 16]);
            }
        }

        // A binding cannot be empty.
        if lights.is_empty() {
            lights.resize(32, 0);
        }

        Ok(LampFill {
            scene: FillScene::new(device, cache, tiles),
            lights: device.create_buffer_init(&BufferInitDescriptor {
                label: Some("lamp fill lights"),
                contents: &lights,
                usage: BufferUsages::STORAGE,
            }),
            boxes: (tiles.placements.iter())
                .map(|TilePlacement { object, transform }| {
                    world_box(transform, TyVector3U32::ZERO, tiles.objects[*object].bounds)
                })
                .collect(),
            positions: lamps.iter().map(|(_, lamp)| lamp.position).collect(),
        })
    }

    /// Fills the corners of `fills` in `lit`, the lit words of the page
    /// that holds their tiles, and returns once the GPU has. Errors if a
    /// dispatch's submit or its wait fails.
    pub fn fill(
        &self,
        gpu: &Gpu,
        tiles: &TileScene,
        fills: &[LampTile],
        lit: &Buffer,
    ) -> Result<()> {
        if fills.is_empty() {
            return Ok(());
        }

        let Gpu { device, queue, .. } = gpu;
        let placements = tiles.placements.len();
        let mut tile_words: Vec<u32> = Vec::new();
        let mut casters: Vec<u32> = Vec::new();
        let mut recorded: Vec<u32> = Vec::new();

        for (at, fill) in fills.iter().enumerate() {
            let TilePlacement { object, transform } = &tiles.placements[fill.placement];
            let object = &tiles.objects[*object];
            let tile = &object.masks.tiles[fill.tile];
            let (low, high) = world_box(
                transform,
                tile.corner,
                (tile.corner + TILE).min(object.bounds),
            );
            let position = self.positions[fill.lamp];
            let (least, most) = (low.min(position), high.max(position));
            let size = self.scene.sizes[fill.placement.to_usize()];
            let first = casters.len();

            // A coarser copy shadows that copy's cells alone.
            casters.extend(
                (0u32..)
                    .zip(&self.boxes)
                    .zip(&self.scene.sizes)
                    .filter(|&((_, &(low, high)), &cast)| {
                        cast == size
                            && (0..3).all(|axis| {
                                low[axis] - MARGIN <= most[axis]
                                    && high[axis] + MARGIN >= least[axis]
                            })
                    })
                    .map(|((caster, _), _)| caster),
            );

            let index = u32::try_from(at)
                .ok()
                .filter(|&index| index < 1 << 20)
                .expect("a page's lamp tiles number under 2^20");

            tile_words.extend([
                tile.corner.x,
                tile.corner.y,
                tile.corner.z,
                to_word(fill.placement.to_usize()),
                to_word(first),
                to_word(casters.len() - first),
                fill.first,
                to_word(recorded.len()),
                LitFill::NO_BASE,
                0,
                0,
                to_word(fill.lamp * placements),
            ]);

            recorded.extend(
                tile.recorded
                    .iter()
                    .map(|&cell| index << 12 | u32::from(cell)),
            );
        }

        let cells = to_word(recorded.len());
        let casters_at = to_word(tile_words.len());

        tile_words.extend(casters);

        let mut frame = [0; LitFill::FRAME_WORDS];

        frame[..4].copy_from_slice(&[cells, 0, 0, casters_at]);

        let frame = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("lamp fill frame"),
            contents: bytemuck::cast_slice(&frame),
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        });

        let tile_words = storage_words(device, "lamp fill tiles", &tile_words, 8);
        let recorded = storage_words(device, "lamp fill record cells", &recorded, 8);

        let bind_group = (self.scene).bind_group(
            device,
            &frame,
            &self.lights,
            [&tile_words, &recorded, lit],
            None,
        );

        let page = LitPage {
            places: Vec::new(),
            glass_places: Vec::new(),
            lit: lit.clone(),
            pipeline: self.scene.pipeline.clone(),
            bind_group,
            frame,
            cells,
        };

        page.fill(device, queue)
    }
}
