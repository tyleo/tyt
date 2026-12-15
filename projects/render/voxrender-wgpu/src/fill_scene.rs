use crate::{
    GRID_WALK_WGSL, PassTerms, TilePlacement, TileScene, placed_bytes, storage_words, to_word,
};
use branded_id::IdVec;
use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, Buffer, BufferUsages, ComputePipeline,
    ComputePipelineDescriptor, Device, PipelineCache, PipelineCompilationOptions,
    ShaderModuleDescriptor, ShaderRuntimeChecks, ShaderSource,
    util::{BufferInitDescriptor, DeviceExt},
};

/// What every fill of a scene's corner shadows reads, whichever light casts
/// them.
pub struct FillScene {
    pub pipeline: ComputePipeline,

    /// `grid_walk.wgsl`'s `Placement` for each placement.
    pub placements: Buffer,

    /// Each object's [`CasterTiles`](crate::CasterTiles)' words.
    pub casters: Buffer,

    /// `lit_fill.wgsl`'s `passes`: three `vec4<f32>`s for each key, a
    /// material's place plus one. Key zero passes the light whole.
    pub passes: Buffer,

    /// Each placement's object's [`span`](crate::ObjectTiles::span).
    pub sizes: Vec<u32>,

    /// The `bases` of a fill whose tiles take none.
    pub no_bases: Buffer,
}

impl FillScene {
    /// The bytes of `grid_walk.wgsl`'s `Placement`. The fill leaves the two
    /// `Steps` that end it unread.
    pub const PLACEMENT_BYTES: usize = 272;

    /// The offset of a `Placement`'s floats, past its bounds and its
    /// casters' offset.
    pub const PLACED_OFFSET: usize = 32;

    /// Uploads what a fill of `tiles` reads. Panics for a scene a baked file
    /// gave, whose objects keep no casters.
    pub fn new(device: &Device, cache: Option<&PipelineCache>, tiles: &TileScene) -> Self {
        let mut caster_words = Vec::new();
        let mut offsets = IdVec::new();

        for object in &tiles.objects {
            let casters = (object.casters.as_ref())
                .expect("a scene whose shadows fill keeps each object's casters");

            offsets.push(to_word(caster_words.len()));
            caster_words.extend(&casters.words);
        }

        let passes: Vec<f32> = [[0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]]
            .into_iter()
            .chain(tiles.materials.iter().map(|material| {
                let PassTerms {
                    most,
                    uncovered,
                    reflectance,
                    rise,
                } = PassTerms::new(material);

                [
                    most.red,
                    most.green,
                    most.blue,
                    uncovered,
                    reflectance.red,
                    reflectance.green,
                    reflectance.blue,
                    0.0,
                    rise.red,
                    rise.green,
                    rise.blue,
                    0.0,
                ]
            }))
            .flatten()
            .map(|value| value as f32)
            .collect();

        let mut placement_bytes = Vec::new();

        for TilePlacement { object, transform } in &tiles.placements {
            let start = placement_bytes.len();
            let bounds = tiles.objects[*object].bounds.to_array();

            placement_bytes.extend(bounds.into_iter().chain([0]).flat_map(u32::to_le_bytes));
            placement_bytes.extend(
                [offsets[*object], 0, 0, 0]
                    .into_iter()
                    .flat_map(u32::to_le_bytes),
            );

            placement_bytes.extend(placed_bytes(transform));
            placement_bytes.resize(start + Self::PLACEMENT_BYTES, 0);
        }

        // A binding cannot be empty.
        if placement_bytes.is_empty() {
            placement_bytes.resize(Self::PLACEMENT_BYTES, 0);
        }

        // A view whose placements move writes their placements.
        let init = |label, contents: &[u8]| {
            device.create_buffer_init(&BufferInitDescriptor {
                label: Some(label),
                contents,
                usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
            })
        };

        // SAFETY: an invocation past a page's cells returns. A cell
        // indexes its placed tile, which indexes its placement, its
        // casters, and its light's entries. The walk reads a cell only
        // inside its placement's grid, and each of its loops ends within a
        // grid's extent. A cell inside a grid lies in one of its tiles,
        // whose word leads to the tile's words. A cell's key indexes
        // `passes`, which holds each key up to the greatest.
        let module = unsafe {
            device.create_shader_module_trusted(
                ShaderModuleDescriptor {
                    label: Some("lit fill"),
                    source: ShaderSource::Wgsl(
                        format!("{GRID_WALK_WGSL}\n{}", include_str!("lit_fill.wgsl")).into(),
                    ),
                },
                ShaderRuntimeChecks::unchecked(),
            )
        };

        FillScene {
            pipeline: device.create_compute_pipeline(&ComputePipelineDescriptor {
                label: Some("lit fill"),
                layout: None,
                module: &module,
                entry_point: Some("main"),
                compilation_options: PipelineCompilationOptions::default(),
                cache,
            }),
            placements: init("lit fill placements", &placement_bytes),
            casters: storage_words(device, "lit fill cells", &caster_words, 8),
            passes: init("lit fill passes", bytemuck::cast_slice(&passes)),
            sizes: (tiles.placements.iter())
                .map(|placed| tiles.objects[placed.object].span)
                .collect(),
            no_bases: storage_words(device, "lit fill no bases", &[], 1),
        }
    }

    /// The bind group of a fill over the given buffers and the scene's. A
    /// fill whose tiles take no base words takes no `bases`.
    pub fn bind_group(
        &self,
        device: &Device,
        frame: &Buffer,
        lights: &Buffer,
        [tiles, recorded, lit]: [&Buffer; 3],
        bases: Option<&Buffer>,
    ) -> BindGroup {
        device.create_bind_group(&BindGroupDescriptor {
            label: Some("lit fill"),
            layout: &self.pipeline.get_bind_group_layout(0),
            entries: &[
                frame,
                &self.placements,
                &self.casters,
                lights,
                tiles,
                recorded,
                lit,
                &self.passes,
                bases.unwrap_or(&self.no_bases),
            ]
            .iter()
            .zip(0u32..)
            .map(|(buffer, binding)| BindGroupEntry {
                binding,
                resource: buffer.as_entire_binding(),
            })
            .collect::<Vec<_>>(),
        })
    }
}
