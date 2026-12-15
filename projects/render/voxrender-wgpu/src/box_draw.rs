use crate::{BViewPage, BoxBindings, BoxFaces, BoxPart, BoxRun, BoxWords, ViewTarget, to_word};
use branded_id::{IdVec, UsizeId};
use std::{num::NonZeroU64, ops::Range};
use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayout, BindGroupLayoutDescriptor,
    BindGroupLayoutEntry, BindingResource, BindingType, BlendComponent, BlendFactor,
    BlendOperation, BlendState, Buffer, BufferBindingType, BufferDescriptor, BufferUsages, Color,
    ColorTargetState, ColorWrites, CommandEncoder, CompareFunction, DepthBiasState,
    DepthStencilState, Device, Face, FragmentState, FrontFace, IndexFormat, MultisampleState,
    PipelineCache, PipelineCompilationOptions, PipelineLayout, PipelineLayoutDescriptor,
    PrimitiveState, PrimitiveTopology, Queue, RenderPass, RenderPipeline, RenderPipelineDescriptor,
    SamplerBindingType, ShaderModule, ShaderStages, StencilState, TextureFormat, TextureSampleType,
    TextureViewDimension, VertexAttribute, VertexBufferLayout, VertexFormat, VertexState,
    VertexStepMode,
    util::{BufferInitDescriptor, DeviceExt},
};

/// A box's three faces toward the view, two triangles each over the 7
/// corners the faces hold. Bit `a` of a corner picks the far side on axis
/// `a`. A face's triangles start at its corner that no other face holds.
const FRONTS: [u16; 18] = [6, 0, 4, 6, 2, 0, 5, 0, 1, 5, 4, 0, 3, 0, 2, 3, 1, 0];

/// A box's 12 triangles over its 8 corners, wound counterclockwise from
/// outside. Bit `a` of a corner picks the box's high face on axis `a`.
///
/// Both triangles of a face start at a corner where no other face's
/// triangles start, so a flat output of that corner reaches the face's
/// fragments alone. The low face on axis `a` starts at corner `a`, and the
/// high face at corner `7 - a`.
const TRIANGLES: [u16; 36] = [
    0, 4, 6, 0, 6, 2, 7, 5, 1, 7, 1, 3, 1, 5, 4, 1, 4, 0, 6, 7, 3, 6, 3, 2, 2, 3, 1, 2, 1, 0, 5, 7,
    6, 5, 6, 4,
];

/// The steps of depth a glass face draws nearer by. A glass box can share
/// a face's plane with the opaque box of its tile and draws before it.
const GLASS_BIAS: i32 = 1024;

/// What picks a run's pipeline: its module, its vertex and fragment entries,
/// whether it draws its boxes' back faces, and whether it draws glass.
type PipelineKey<'a> = (usize, &'a str, &'a str, bool, bool);

/// A view's boxes and the pipelines that draw their faces, with depth in
/// [`DEPTH`](Self::DEPTH). Each [`BoxRun`] draws in a pass of its own,
/// which loads what the pass before it stored. A pass a run is deliberate
/// because on Quest a second draw in a pass slows the whole pass.
pub struct BoxDraw {
    parts: Vec<Part>,

    /// The runs in draw order. A draw has none until its first
    /// [`rewrite`](Self::rewrite).
    runs: Vec<Run>,

    /// Each page's bindings.
    bind_groups: IdVec<BViewPage, BindGroup>,

    corners: Buffer,

    indices: Buffer,

    /// Three `vec4<u32>`s per box.
    boxes: Buffer,

    /// The boxes of the moving runs, and their runs.
    moving: Option<Buffer>,
    moving_runs: Vec<Run>,

    bind_group_layout: BindGroupLayout,

    layout: PipelineLayout,

    /// What [`hole`](Self::hole) draws before the runs.
    hole: Option<RenderPipeline>,

    /// What [`backdrop`](Self::backdrop) draws before the glass.
    backdrop: Option<RenderPipeline>,

    /// What [`cover`](Self::cover) draws after the runs, and the pixels
    /// [`cover_within`](Self::cover_within) set.
    cover: Option<(RenderPipeline, [u32; 4])>,

    /// The width and height [`draw_within`](Self::draw_within) set.
    within: Option<[u32; 2]>,
}

/// What draws one part's boxes.
#[derive(Clone)]
struct Part {
    pipeline: RenderPipeline,

    /// What [`backdrop_behind_glass`](BoxDraw::backdrop_behind_glass) draws
    /// a glass part's faces through, or `None` for no backdrop behind them.
    behind: Option<RenderPipeline>,

    /// A part of front faces draws each box's three faces toward the view,
    /// where any other part draws over its boxes' corners.
    faces: BoxFaces,

    glass: bool,
}

/// What a pipeline of a part's faces does with their fragments.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Shading {
    /// Writes their color and depth.
    Opaque,

    /// Lays their light over the target by dual-source blending and writes
    /// no depth.
    Glass,

    /// Places them at the depth a pass clears to and writes their color.
    /// The color lands only where no box drew.
    Farthest,
}

/// One of a draw's passes.
enum Step<'a> {
    /// A run of boxes, with the buffer that holds them.
    Run(&'a Run, &'a Buffer),

    /// The [`backdrop`](BoxDraw::backdrop).
    Backdrop(&'a RenderPipeline),

    /// The glass runs' faces as
    /// [`backdrop_behind_glass`](BoxDraw::backdrop_behind_glass) draws them.
    BehindGlass,

    /// The [`cover`](BoxDraw::cover), with its pixels.
    Cover(&'a RenderPipeline, [u32; 4]),

    /// The one pass of a draw with nothing else to draw. It clears the
    /// target.
    Clear,
}

/// One run of a draw's boxes.
struct Run {
    /// The run's part among the draw's.
    part: usize,

    /// The page whose bindings the run's boxes read.
    page: UsizeId<BViewPage>,

    boxes: Range<u32>,
}

impl BoxDraw {
    /// The bytes of a box's three `vec4<u32>`s.
    pub const BOX_BYTES: usize = size_of::<BoxWords>();

    /// The depth format. Depth runs reversed in f32.
    pub const DEPTH: TextureFormat = TextureFormat::Depth32Float;

    /// Builds the pipelines over `modules`, whose vertex entries take what
    /// [`box_view_shader`](fn@crate::box_view_shader) lists. A module needs
    /// the entries its parts' faces draw through.
    ///
    /// # Arguments
    ///
    /// 1. `format`: the format of the target the fragments write
    /// 2. `pages`: what the shaders bind in group 0 for each page of the
    ///    boxes, at least one. The pages bind alike but for their buffers
    pub fn new(
        device: &Device,
        cache: Option<&PipelineCache>,
        modules: &[&ShaderModule],
        format: TextureFormat,
        parts: &[BoxPart<'_>],
        pages: &[BoxBindings<'_>],
    ) -> Self {
        let BoxBindings {
            buffers: bindings,
            sampled,
            tlas,
            sky,
        } = pages[0];

        // A buffer cannot be empty.
        let room = parts.iter().map(|part| part.room).sum::<usize>().max(1);

        let init = |label, contents: &[u8], usage| {
            device.create_buffer_init(&BufferInitDescriptor {
                label: Some(label),
                contents,
                usage,
            })
        };

        let corners = init(
            "box corners",
            bytemuck::cast_slice(&[0u32, 1, 2, 3, 4, 5, 6, 7]),
            BufferUsages::VERTEX,
        );
        let indices = init(
            "box indices",
            bytemuck::cast_slice(&[TRIANGLES.as_slice(), &FRONTS].concat()),
            BufferUsages::INDEX,
        );
        let boxes = device.create_buffer(&BufferDescriptor {
            label: Some("boxes"),
            size: (room * Self::BOX_BYTES) as u64,
            usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let buffers = to_word(bindings.len());

        let mut entries: Vec<_> = (0u32..)
            .zip(bindings)
            .map(|(binding, &(visibility, ty, _))| BindGroupLayoutEntry {
                binding,
                visibility,
                ty: BindingType::Buffer {
                    ty,
                    has_dynamic_offset: false,
                    min_binding_size: None::<NonZeroU64>,
                },
                count: None,
            })
            .collect();

        if sampled.is_some() {
            entries.extend([
                BindGroupLayoutEntry {
                    binding: buffers,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Texture {
                        sample_type: TextureSampleType::Float { filterable: true },
                        view_dimension: TextureViewDimension::D2Array,
                        multisampled: false,
                    },
                    count: None,
                },
                BindGroupLayoutEntry {
                    binding: buffers + 1,
                    visibility: ShaderStages::FRAGMENT,
                    ty: BindingType::Sampler(SamplerBindingType::Filtering),
                    count: None,
                },
            ]);
        }

        if tlas.is_some() {
            entries.push(BindGroupLayoutEntry {
                binding: buffers + 2,
                visibility: ShaderStages::FRAGMENT,
                ty: BindingType::AccelerationStructure {
                    vertex_return: false,
                },
                count: None,
            });
        }

        if let Some((_, sky)) = sky {
            let buffer = |binding, ty| BindGroupLayoutEntry {
                binding,
                visibility: ShaderStages::FRAGMENT,
                ty: BindingType::Buffer {
                    ty,
                    has_dynamic_offset: false,
                    min_binding_size: None::<NonZeroU64>,
                },
                count: None,
            };

            entries.extend([
                buffer(buffers + 3, BufferBindingType::Uniform),
                buffer(buffers + 4, BufferBindingType::Storage { read_only: true }),
            ]);

            entries.extend(sky.background_layout(buffers + 5));
        }

        // The pipelines share the layout, so one bind group serves them all.
        let bind_group_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("box raster"),
            entries: &entries,
        });

        let layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("box raster"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });

        let pipeline = |module: usize, vertex, fragment, backs, glass| {
            let shading = if glass {
                Shading::Glass
            } else {
                Shading::Opaque
            };

            face_pipeline(
                device,
                cache,
                &layout,
                format,
                (modules[module], vertex, fragment),
                backs,
                shading,
            )
        };

        let mut drawn = Vec::new();

        // The pipelines built so far, for a later part to share.
        let mut built: Vec<(PipelineKey<'_>, RenderPipeline)> = Vec::new();

        let mut shared = |module, vertex: &'static str, fragment, backs, glass| {
            let key = (module, vertex, fragment, backs, glass);

            let found = built
                .iter()
                .find(|(built, _)| *built == key)
                .map(|(_, pipeline)| pipeline.clone());

            found.unwrap_or_else(|| {
                let pipeline = pipeline(module, vertex, fragment, backs, glass);

                built.push((key, pipeline.clone()));

                pipeline
            })
        };

        for part in parts {
            let (vertex, backs) = faces_entry(part.faces);

            drawn.push(Part {
                pipeline: shared(part.module, vertex, part.fragment, backs, part.glass),
                behind: None,
                faces: part.faces,
                glass: part.glass,
            });
        }

        BoxDraw {
            parts: drawn,
            runs: Vec::new(),
            bind_groups: bind_groups(device, &bind_group_layout, pages),
            corners,
            indices,
            boxes,
            moving: None,
            moving_runs: Vec::new(),
            bind_group_layout,
            layout,
            hole: None,
            backdrop: None,
            cover: None,
            within: None,
        }
    }

    /// A draw over `pages` that shares the draw's pipelines, its backdrop's
    /// and its cover's included, and has room for as many boxes. It draws no
    /// hole.
    pub fn share(&self, device: &Device, pages: &[BoxBindings<'_>]) -> Self {
        let boxes = device.create_buffer(&BufferDescriptor {
            label: Some("boxes"),
            size: self.boxes.size(),
            usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        BoxDraw {
            parts: self.parts.clone(),
            runs: Vec::new(),
            bind_groups: bind_groups(device, &self.bind_group_layout, pages),
            corners: self.corners.clone(),
            indices: self.indices.clone(),
            boxes,
            moving: None,
            moving_runs: Vec::new(),
            bind_group_layout: self.bind_group_layout.clone(),
            layout: self.layout.clone(),
            hole: None,
            backdrop: self.backdrop.clone(),
            cover: (self.cover.as_ref()).map(|(pipeline, _)| (pipeline.clone(), [0; 4])),
            within: None,
        }
    }

    /// Sets the width and height of the target the passes draw within,
    /// from its first pixel. Without them the passes draw over the whole
    /// target.
    pub fn draw_within(&mut self, size: Option<[u32; 2]>) {
        self.within = size;
    }

    /// Adds a pass before the glass that draws one triangle where no box
    /// drew. `module`'s `vertex` entry places its three vertices at the
    /// depth a pass clears to. Its `fragment` entry's color replaces the
    /// target's. Both entries bind what the boxes' do.
    pub fn backdrop(
        &mut self,
        device: &Device,
        cache: Option<&PipelineCache>,
        module: &ShaderModule,
        vertex: &str,
        fragment: &str,
        format: TextureFormat,
    ) {
        self.backdrop = Some(self.fill(device, cache, module, vertex, fragment, format, None));
    }

    /// Adds a pass before the glass that draws the glass parts' faces at the
    /// depth a pass clears to, where no box drew. `module`'s vertex entries
    /// place them there under its `FARTHEST` override. Its `fragment` entry's
    /// color replaces the target's.
    pub fn backdrop_behind_glass(
        &mut self,
        device: &Device,
        cache: Option<&PipelineCache>,
        module: &ShaderModule,
        fragment: &str,
        format: TextureFormat,
    ) {
        for part in self.parts.iter_mut().filter(|part| part.glass) {
            let (vertex, backs) = faces_entry(part.faces);

            part.behind = Some(face_pipeline(
                device,
                cache,
                &self.layout,
                format,
                (module, vertex, fragment),
                backs,
                Shading::Farthest,
            ));
        }
    }

    /// Adds a last pass that draws one triangle where no box drew. `module`'s
    /// `vertex` entry places its three vertices at the depth a pass clears
    /// to. Its `fragment` entry's color, premultiplied, lies over the
    /// target's by the color's alpha, and the target keeps its alpha. Both
    /// entries bind what the boxes' do. The pass draws nothing until
    /// [`cover_within`](Self::cover_within) gives it pixels.
    pub fn cover(
        &mut self,
        device: &Device,
        cache: Option<&PipelineCache>,
        module: &ShaderModule,
        vertex: &str,
        fragment: &str,
        format: TextureFormat,
    ) {
        let blend = BlendState {
            color: BlendComponent {
                src_factor: BlendFactor::One,
                dst_factor: BlendFactor::OneMinusSrcAlpha,
                operation: BlendOperation::Add,
            },
            alpha: BlendComponent {
                src_factor: BlendFactor::Zero,
                dst_factor: BlendFactor::One,
                operation: BlendOperation::Add,
            },
        };

        let pipeline = self.fill(device, cache, module, vertex, fragment, format, Some(blend));

        self.cover = Some((pipeline, [0; 4]));
    }

    /// A pipeline that draws one triangle where no box drew, as
    /// [`backdrop`](Self::backdrop) and [`cover`](Self::cover) take it, with
    /// `blend` on the target.
    #[allow(clippy::too_many_arguments)]
    fn fill(
        &self,
        device: &Device,
        cache: Option<&PipelineCache>,
        module: &ShaderModule,
        vertex: &str,
        fragment: &str,
        format: TextureFormat,
        blend: Option<BlendState>,
    ) -> RenderPipeline {
        device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some(fragment),
            layout: Some(&self.layout),
            vertex: VertexState {
                module,
                entry_point: Some(vertex),
                compilation_options: PipelineCompilationOptions::default(),
                buffers: &[],
            },
            primitive: PrimitiveState::default(),
            depth_stencil: Some(DepthStencilState {
                format: Self::DEPTH,
                depth_write_enabled: Some(false),
                depth_compare: Some(CompareFunction::Equal),
                stencil: StencilState::default(),
                bias: DepthBiasState::default(),
            }),
            multisample: MultisampleState::default(),
            fragment: Some(FragmentState {
                module,
                entry_point: Some(fragment),
                compilation_options: PipelineCompilationOptions::default(),
                targets: &[Some(ColorTargetState {
                    format,
                    blend,
                    write_mask: ColorWrites::ALL,
                })],
            }),
            multiview_mask: ViewTarget::EYES,
            cache,
        })
    }

    /// Has the first pass draw a rectangle at the nearest depth before its
    /// run, which keeps the boxes from drawing within it. `module`'s
    /// `place_hole` entry places the rectangle's four corners, and its
    /// `hole` entry colors its fragments.
    pub fn hole(
        &mut self,
        device: &Device,
        cache: Option<&PipelineCache>,
        module: &ShaderModule,
        format: TextureFormat,
    ) {
        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("hole"),
            layout: Some(&self.layout),
            vertex: VertexState {
                module,
                entry_point: Some("place_hole"),
                compilation_options: PipelineCompilationOptions::default(),
                buffers: &[],
            },
            primitive: PrimitiveState {
                topology: PrimitiveTopology::TriangleStrip,
                ..PrimitiveState::default()
            },
            depth_stencil: Some(DepthStencilState {
                format: Self::DEPTH,
                depth_write_enabled: Some(true),
                depth_compare: Some(CompareFunction::Always),
                stencil: StencilState::default(),
                bias: DepthBiasState::default(),
            }),
            multisample: MultisampleState::default(),
            fragment: Some(FragmentState {
                module,
                entry_point: Some("hole"),
                compilation_options: PipelineCompilationOptions::default(),
                targets: &[Some(ColorTargetState {
                    format,
                    blend: None,
                    write_mask: ColorWrites::ALL,
                })],
            }),
            multiview_mask: ViewTarget::EYES,
            cache,
        });

        self.hole = Some(pipeline);
    }

    /// Sets the rectangle of the target the [`cover`](Self::cover) draws
    /// within, as its left, top, width, and height inside the pixels the
    /// passes draw within.
    pub fn cover_within(&mut self, pixels: [u32; 4]) {
        if let Some((_, within)) = &mut self.cover {
            *within = pixels;
        }
    }

    /// Replaces the boxes with `boxes`, three `vec4<u32>`s each, which the
    /// runs of `runs` take in draw order. Panics unless `boxes` holds the
    /// runs' boxes and no more than the draw has room for.
    pub fn rewrite(&mut self, queue: &Queue, boxes: &[BoxWords], runs: &[BoxRun]) {
        let held: u64 = runs.iter().map(|run| u64::from(run.count)).sum();
        let bytes: &[u8] = bytemuck::cast_slice(boxes);

        assert_eq!(boxes.len() as u64, held, "the runs cover the boxes");
        assert!(
            bytes.len() as u64 <= self.boxes.size(),
            "the runs hold no more boxes than the draw has room for"
        );

        queue.write_buffer(&self.boxes, 0, bytes);

        self.runs = self.runs_of(runs);
    }

    /// Replaces the moving runs' boxes with `boxes`, which the runs of
    /// `runs` take in draw order. The draw grows its room for them as it
    /// needs. Panics unless `boxes` holds the runs' boxes.
    pub fn rewrite_moving(
        &mut self,
        device: &Device,
        queue: &Queue,
        boxes: &[BoxWords],
        runs: &[BoxRun],
    ) {
        let held: u64 = runs.iter().map(|run| u64::from(run.count)).sum();
        let bytes: &[u8] = bytemuck::cast_slice(boxes);

        assert_eq!(boxes.len() as u64, held, "the runs cover the boxes");

        let room = self.moving.as_ref().map_or(0, Buffer::size);

        if bytes.len() as u64 > room {
            self.moving = Some(device.create_buffer(&BufferDescriptor {
                label: Some("moving boxes"),
                size: (bytes.len() as u64).max(2 * room),
                usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }

        if let Some(moving) = &self.moving {
            queue.write_buffer(moving, 0, bytes);
        }

        self.moving_runs = self.runs_of(runs);
    }

    /// Replaces the box at `at` among those the last
    /// [`rewrite`](Self::rewrite) gave with `words`.
    pub fn rewrite_at(&self, queue: &Queue, at: u32, words: &BoxWords) {
        let offset = u64::from(at) * Self::BOX_BYTES as u64;

        queue.write_buffer(&self.boxes, offset, bytemuck::bytes_of(words));
    }

    /// The runs of `runs`, which take their boxes in draw order. Panics
    /// unless each draws one of the draw's parts over one of its pages.
    fn runs_of(&self, runs: &[BoxRun]) -> Vec<Run> {
        let mut first = 0;
        let mut held = Vec::with_capacity(runs.len());

        for &BoxRun { part, page, count } in runs {
            assert!(
                part < self.parts.len() && page < self.bind_groups.end(),
                "a run draws one of the draw's parts over one of its pages"
            );

            if count > 0 {
                held.push(Run {
                    part,
                    page,
                    boxes: first..first + count,
                });
            }

            first += count;
        }

        held
    }

    /// Encodes the draw's passes over `target`: one for each run that holds
    /// boxes and one for a [`backdrop`](Self::backdrop) or a
    /// [`backdrop_behind_glass`](Self::backdrop_behind_glass) before the
    /// glass's, or one for a draw that holds neither, then one for a
    /// [`cover`](Self::cover). The first clears the color to `clear`.
    pub fn encode(
        &self,
        encoder: &mut CommandEncoder,
        label: &str,
        target: &ViewTarget<'_>,
        clear: Color,
    ) {
        let steps = self.steps();

        for (at, step) in steps.iter().enumerate() {
            let clear = (at == 0).then_some(clear);
            let mut pass = target.begin(encoder, label, clear, at + 1 == steps.len());

            self.draw(&mut pass, at == 0, step);
        }
    }

    /// The draw's passes in order. The moving runs go first because their
    /// depth rejects the opaque parts' fragments behind them before they
    /// march.
    fn steps(&self) -> Vec<Step<'_>> {
        let glass = |run: &&Run| self.parts[run.part].glass;
        let opaque = self.runs.iter().filter(|run| !glass(run));
        let moving = (self.moving.iter())
            .flat_map(|moving| self.moving_runs.iter().zip([moving].into_iter().cycle()));

        let mut steps: Vec<_> = moving
            .chain(opaque.map(|run| (run, &self.boxes)))
            .map(|(run, boxes)| Step::Run(run, boxes))
            .collect();

        if let Some(backdrop) = &self.backdrop {
            steps.push(Step::Backdrop(backdrop));
        }

        if self
            .runs
            .iter()
            .any(|run| self.parts[run.part].behind.is_some())
        {
            steps.push(Step::BehindGlass);
        }

        steps.extend(
            (self.runs.iter())
                .filter(glass)
                .map(|run| Step::Run(run, &self.boxes)),
        );

        if steps.is_empty() {
            steps.push(Step::Clear);
        }

        if let Some((cover, pixels)) = &self.cover {
            steps.push(Step::Cover(cover, *pixels));
        }

        steps
    }

    fn draw_run(
        &self,
        pass: &mut RenderPass<'_>,
        run: &Run,
        boxes: &Buffer,
        pipeline: &RenderPipeline,
    ) {
        // A box's corners make the first triangles of `indices`, and its
        // three faces toward the view make the rest.
        let corners = 0..TRIANGLES.len() as u32;
        let fronts = corners.end..corners.end + FRONTS.len() as u32;
        let faces = self.parts[run.part].faces;

        pass.set_bind_group(0, &self.bind_groups[run.page], &[]);
        pass.set_vertex_buffer(0, self.corners.slice(..));
        pass.set_vertex_buffer(1, boxes.slice(..));
        pass.set_index_buffer(self.indices.slice(..), IndexFormat::Uint16);
        pass.set_pipeline(pipeline);
        pass.draw_indexed(
            if faces == BoxFaces::Front {
                fronts
            } else {
                corners
            },
            0,
            run.boxes.clone(),
        );
    }

    /// Draws `step` into `pass`. The `first` pass also draws the hole.
    fn draw(&self, pass: &mut RenderPass<'_>, first: bool, step: &Step<'_>) {
        if let Some([width, height]) = self.within {
            pass.set_viewport(0.0, 0.0, width as f32, height as f32, 0.0, 1.0);
            pass.set_scissor_rect(0, 0, width, height);
        }

        if let Some(hole) = self.hole.as_ref().filter(|_| first) {
            pass.set_bind_group(0, &self.bind_groups.as_slice()[0], &[]);
            pass.set_pipeline(hole);
            pass.draw(0..4, 0..1);
        }

        match step {
            Step::Run(run, boxes) => {
                self.draw_run(pass, run, boxes, &self.parts[run.part].pipeline);
            }

            Step::BehindGlass => {
                for run in &self.runs {
                    if let Some(behind) = &self.parts[run.part].behind {
                        self.draw_run(pass, run, &self.boxes, behind);
                    }
                }
            }

            Step::Backdrop(backdrop) => {
                pass.set_bind_group(0, &self.bind_groups.as_slice()[0], &[]);
                pass.set_pipeline(backdrop);
                pass.draw(0..3, 0..1);
            }

            &Step::Cover(cover, [left, top, width, height]) => {
                if width > 0 && height > 0 {
                    pass.set_scissor_rect(left, top, width, height);
                    pass.set_bind_group(0, &self.bind_groups.as_slice()[0], &[]);
                    pass.set_pipeline(cover);
                    pass.draw(0..3, 0..1);
                }
            }

            Step::Clear => {}
        }
    }
}

/// A part's vertex entry for its `faces`, and whether the entry draws the
/// faces away from the view.
fn faces_entry(faces: BoxFaces) -> (&'static str, bool) {
    match faces {
        BoxFaces::Front => ("place_front", false),
        BoxFaces::NearBack => ("place_near", true),
        BoxFaces::Held => ("place_held", true),
    }
}

/// A pipeline that draws boxes' faces as `shading` asks. With `backs`, it
/// draws the faces away from the view.
fn face_pipeline(
    device: &Device,
    cache: Option<&PipelineCache>,
    layout: &PipelineLayout,
    format: TextureFormat,
    (module, vertex, fragment): (&ShaderModule, &str, &str),
    backs: bool,
    shading: Shading,
) -> RenderPipeline {
    let glass = shading == Shading::Glass;
    let farthest = shading == Shading::Farthest;

    device.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some(fragment),
        layout: Some(layout),
        vertex: VertexState {
            module,
            entry_point: Some(vertex),
            compilation_options: PipelineCompilationOptions {
                constants: if farthest { &[("FARTHEST", 1.0)] } else { &[] },
                ..PipelineCompilationOptions::default()
            },
            buffers: &[
                Some(VertexBufferLayout {
                    array_stride: 4,
                    step_mode: VertexStepMode::Vertex,
                    attributes: &[VertexAttribute {
                        format: VertexFormat::Uint32,
                        offset: 0,
                        shader_location: 0,
                    }],
                }),
                Some(VertexBufferLayout {
                    array_stride: BoxDraw::BOX_BYTES as u64,
                    step_mode: VertexStepMode::Instance,
                    attributes: &[
                        VertexAttribute {
                            format: VertexFormat::Uint32x4,
                            offset: 0,
                            shader_location: 1,
                        },
                        VertexAttribute {
                            format: VertexFormat::Uint32x4,
                            offset: 16,
                            shader_location: 2,
                        },
                        VertexAttribute {
                            format: VertexFormat::Uint32x4,
                            offset: 32,
                            shader_location: 3,
                        },
                    ],
                }),
            ],
        },
        primitive: PrimitiveState {
            front_face: FrontFace::Ccw,
            cull_mode: Some(if backs { Face::Front } else { Face::Back }),
            ..PrimitiveState::default()
        },
        depth_stencil: Some(DepthStencilState {
            format: BoxDraw::DEPTH,
            depth_write_enabled: Some(shading == Shading::Opaque),
            depth_compare: Some(if farthest {
                CompareFunction::Equal
            } else {
                CompareFunction::Greater
            }),
            stencil: StencilState::default(),
            bias: DepthBiasState {
                constant: if glass { GLASS_BIAS } else { 0 },
                ..DepthBiasState::default()
            },
        }),
        multisample: MultisampleState::default(),
        fragment: Some(FragmentState {
            module,
            entry_point: Some(fragment),
            compilation_options: PipelineCompilationOptions::default(),
            targets: &[Some(ColorTargetState {
                format,
                // Max keeps the depth code under glass. Glass over the sky
                // raises the sky's code to the farthest.
                blend: glass.then_some(BlendState {
                    color: BlendComponent {
                        src_factor: BlendFactor::One,
                        dst_factor: BlendFactor::Src1,
                        operation: BlendOperation::Add,
                    },
                    alpha: BlendComponent {
                        src_factor: BlendFactor::One,
                        dst_factor: BlendFactor::One,
                        operation: BlendOperation::Max,
                    },
                }),
                write_mask: ColorWrites::ALL,
            })],
        }),
        multiview_mask: ViewTarget::EYES,
        cache,
    })
}

/// Each page's bindings under `layout`.
fn bind_groups(
    device: &Device,
    layout: &BindGroupLayout,
    pages: &[BoxBindings<'_>],
) -> IdVec<BViewPage, BindGroup> {
    let bind_groups = pages
        .iter()
        .map(|page| {
            let buffers = to_word(page.buffers.len());

            let mut resources: Vec<_> = (0u32..)
                .zip(page.buffers)
                .map(|(binding, (_, _, buffer))| BindGroupEntry {
                    binding,
                    resource: buffer.as_entire_binding(),
                })
                .collect();

            if let Some((texture, sampler)) = page.sampled {
                resources.extend([
                    BindGroupEntry {
                        binding: buffers,
                        resource: BindingResource::TextureView(texture),
                    },
                    BindGroupEntry {
                        binding: buffers + 1,
                        resource: BindingResource::Sampler(sampler),
                    },
                ]);
            }

            if let Some(tlas) = page.tlas {
                resources.push(BindGroupEntry {
                    binding: buffers + 2,
                    resource: BindingResource::AccelerationStructure(tlas),
                });
            }

            if let Some((view, sky)) = page.sky {
                resources.extend([
                    BindGroupEntry {
                        binding: buffers + 3,
                        resource: view.as_entire_binding(),
                    },
                    BindGroupEntry {
                        binding: buffers + 4,
                        resource: sky.words.as_entire_binding(),
                    },
                ]);

                resources.extend(sky.background_bindings(buffers + 5));
            }

            device.create_bind_group(&BindGroupDescriptor {
                label: Some("box raster"),
                layout,
                entries: &resources,
            })
        })
        .collect();

    IdVec::from_vec(bind_groups)
}
