use crate::{Gpu, LampBakeTile, LitPage, Result, TilePlacement, TileScene, storage_words, to_word};
use ty_math::TyVector3F64;
use wgpu::{
    BindGroupDescriptor, BindGroupEntry, Buffer, BufferUsages, ComputePipeline,
    ComputePipelineDescriptor, Device, PipelineCache, PipelineCompilationOptions,
    ShaderModuleDescriptor, ShaderRuntimeChecks, ShaderSource,
    util::{BufferInitDescriptor, DeviceExt},
};

/// The GPU bake of the diffuse light a view's baked point and spot lights
/// shed on each face corner, a page's [`LampBakeTile`]s at a time. The
/// lamps' corner shadows fill before it.
pub struct LampBake {
    pipeline: ComputePipeline,
}

impl LampBake {
    /// Compiles the bake.
    pub fn new(device: &Device, cache: Option<&PipelineCache>) -> Self {
        // SAFETY: an invocation past a dispatch's cells returns. A record
        // cell indexes its tile, whose entries, corners, and baked words
        // `LampLayout` laid out within the page's words, as it did the
        // lamps' terms.
        let module = unsafe {
            device.create_shader_module_trusted(
                ShaderModuleDescriptor {
                    label: Some("lamp bake"),
                    source: ShaderSource::Wgsl(include_str!("lamp_bake.wgsl").into()),
                },
                ShaderRuntimeChecks::unchecked(),
            )
        };

        LampBake {
            pipeline: device.create_compute_pipeline(&ComputePipelineDescriptor {
                label: Some("lamp bake"),
                layout: None,
                module: &module,
                entry_point: Some("main"),
                compilation_options: PipelineCompilationOptions::default(),
                cache,
            }),
        }
    }

    /// Bakes the corners of `bakes` in `lit`, the lit words of the page
    /// that holds their tiles. The lamps' terms start at word `terms`.
    /// Returns once the GPU has. Errors if a dispatch's submit or its wait
    /// fails.
    pub fn bake(
        &self,
        gpu: &Gpu,
        tiles: &TileScene,
        bakes: &[LampBakeTile],
        lit: &Buffer,
        terms: u32,
    ) -> Result<()> {
        if bakes.is_empty() {
            return Ok(());
        }

        let Gpu { device, queue, .. } = gpu;
        let mut tile_words: Vec<u32> = Vec::new();
        let mut entries: Vec<u32> = Vec::new();
        let mut recorded: Vec<u32> = Vec::new();

        for (at, bake) in bakes.iter().enumerate() {
            let TilePlacement { object, transform } = &tiles.placements[bake.placement];
            let tile = &tiles.objects[*object].masks.tiles[bake.tile];
            let corner = tile.corner.as_dvec3();
            let origin = transform.transform_point(corner);

            let [x, y, z] = [TyVector3F64::X, TyVector3F64::Y, TyVector3F64::Z]
                .map(|axis| transform.transform_point(corner + axis) - origin);

            let index = u32::try_from(at)
                .ok()
                .filter(|&index| index < 1 << 20)
                .expect("a page's baked tiles number under 2^20");

            let words = [
                bake.first,
                to_word(entries.len() / 2),
                to_word(bake.lamps.len()),
                to_word(recorded.len()),
            ];

            for (point, word) in [origin, x, y, z].into_iter().zip(words) {
                tile_words.extend(point.to_array().map(|value| (value as f32).to_bits()));
                tile_words.push(word);
            }

            entries
                .extend((bake.lamps.iter()).flat_map(|&(lamp, corners)| [to_word(lamp), corners]));

            recorded.extend(
                tile.recorded
                    .iter()
                    .map(|&cell| index << 12 | u32::from(cell)),
            );
        }

        let cells = to_word(recorded.len());

        let frame = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("lamp bake frame"),
            contents: bytemuck::cast_slice(&[cells, 0, terms, 0]),
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        });

        let tile_words = storage_words(device, "lamp bake tiles", &tile_words, 16);
        let entries = storage_words(device, "lamp bake entries", &entries, 2);
        let recorded = storage_words(device, "lamp bake record cells", &recorded, 1);
        let buffers = [&frame, &tile_words, &entries, &recorded, lit];

        let bind_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("lamp bake"),
            layout: &self.pipeline.get_bind_group_layout(0),
            entries: &(buffers.iter().zip(0u32..))
                .map(|(buffer, binding)| BindGroupEntry {
                    binding,
                    resource: buffer.as_entire_binding(),
                })
                .collect::<Vec<_>>(),
        });

        let page = LitPage {
            places: Vec::new(),
            glass_places: Vec::new(),
            lit: lit.clone(),
            pipeline: self.pipeline.clone(),
            bind_group,
            frame,
            cells,
        };

        page.fill(device, queue)
    }
}
