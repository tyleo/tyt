use crate::{BoxView, Error, Result, ViewEye, ViewSky, ViewTarget, eye_texture};
use bytemuck::{Pod, Zeroable};
use std::cell::Cell;
use ty_math::TyMatrix4x4F64;
use voxrender::SkyBackgroundKind;
use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayout, BindGroupLayoutDescriptor,
    BindGroupLayoutEntry, BindingResource, BindingType, Buffer, BufferBindingType,
    BufferDescriptor, BufferUsages, Color, ColorTargetState, ColorWrites, CommandEncoder, Device,
    FilterMode, FragmentState, LoadOp, MultisampleState, Operations, PipelineCache,
    PipelineCompilationOptions, PipelineLayoutDescriptor, PrimitiveState, Queue,
    RenderPassColorAttachment, RenderPassDescriptor, RenderPipeline, RenderPipelineDescriptor,
    Sampler, SamplerBindingType, SamplerDescriptor, ShaderModuleDescriptor, ShaderSource,
    ShaderStages, StoreOp, TextureFormat, TextureSampleType, TextureUsages, TextureView,
    TextureViewDescriptor, TextureViewDimension, VertexState,
};

/// The most frames a history weighs as much as while its eyes move. Fewer
/// frames leave more of the shimmer of fine cells. More frames smear a
/// moving view further.
const MOVING: f64 = 9.0;

/// The most frames a history weighs as much as while its eyes hold still.
/// A still view's pixels change less from frame to frame the more frames
/// their history weighs.
const RESTING: f64 = 63.0;

/// The most a value of an eye's `Kept::back` differs from a still eye's
/// while the eye counts as still.
const STILL: f64 = 1e-7;

/// The format of the history's color, whose floats keep the parts of a
/// color that a small share of a frame adds.
const FORMAT: TextureFormat = TextureFormat::Rgba16Float;

/// The frames before the eyes' shifts start over.
const SHIFTS: u32 = 16;

/// The cells of the scene's finest cell that the nearest depth code spans.
/// An eye comes far nearer a face than a cell where a wearer grows a model
/// past life size, and a hit nearer than the codes reach keeps no history.
const NEAREST: f64 = 1.0 / 4096.0;

/// The scene's widths that the farthest depth code lies away.
const FARTHEST: f64 = 4.0;

/// What binds the sky for `box_sky.wgsl` in a history whose scene holds one,
/// before its halo and its background.
const SKIED: &str = "
@group(0) @binding(4) var<uniform> sky_view: SkyView;
@group(0) @binding(5) var<storage, read> sky_words: array<u32>;
";

/// The sky of a history whose scene glows.
const HALOED: &str = "
// The halo, a layer an eye.
@group(0) @binding(6) var sky_halo: texture_2d_array<f32>;

// The sky `eye` shows at `spot` across the target, with the halo at `drawn`
// across the scene over it.
fn shown_sky(spot: vec2<f32>, drawn: vec2<f32>, eye: u32) -> vec3<f32> {
    let halo = halo_over(textureSampleLevel(sky_halo, history_sampler, drawn, eye, 0.0).rgb);
    let sky = backdrop(sky_direction(sky_view.shown[eye], spot));

    return min(halo.rgb + sky * (1.0 - halo.a), vec3<f32>(1.0));
}
";

/// The sky of a history whose scene does not glow.
const UNHALOED: &str = "
// The sky `eye` shows at `spot` across the target.
fn shown_sky(spot: vec2<f32>, drawn: vec2<f32>, eye: u32) -> vec3<f32> {
    return backdrop(sky_direction(sky_view.shown[eye], spot));
}
";

/// What stands in for the sky in a history whose scene holds none.
const SKYLESS: &str = "
fn shown_sky(spot: vec2<f32>, drawn: vec2<f32>, eye: u32) -> vec3<f32> {
    return vec3<f32>(0.0);
}
";

/// A [`BoxView`](crate::BoxView)'s history: what each frame settled to,
/// which the next frame mixes into each pixel where the same point shows.
///
/// A frame with a history draws in two steps. Its boxes draw to the
/// [`scene`](Self::scene) through eyes that a part of a pixel shifts, a
/// different part each frame. [`settle`](Self::settle) then mixes the
/// scene with the history into the eyes. A still view's pixels gather
/// samples from across their span. A moving view's pixels keep the frames
/// before, which stills the shimmer of cells about a pixel wide.
///
/// A scene smaller than the target draws fewer pixels a frame. Each of the
/// target's pixels then takes the scene's nearest sample, and the shifts
/// land a sample in every pixel within a few frames. A frame's boxes can
/// draw at fewer pixels still, from the scene's first pixel, as
/// [`draw_at`](Self::draw_at) sets. A pixel whose nearest sample no box
/// drew takes the scene's sky at the pixel's center, so the sky keeps the
/// target's resolution.
pub struct ViewHistory {
    scene: TextureView,

    depth: TextureView,

    /// The two textures that take turns as the history, each with what the
    /// pass that reads it binds.
    held: [(TextureView, BindGroup); 2],

    pipelines: HistoryPipelines,

    /// `view_history.wgsl`'s `Kept`.
    values: Buffer,

    /// The target's width and height.
    size: [u32; 2],

    /// The width and height of the scene's texture.
    room: [u32; 2],

    /// The width and height a frame's boxes draw at, from the scene's
    /// first pixel.
    scene_size: [u32; 2],

    /// Which of [`held`](Self::held) the next pass reads.
    read: usize,

    /// Which of the shifts the next frame draws through.
    shift: u32,

    /// Each eye's clip matrix as of the last frame drawn, with no shift.
    last: Option<[TyMatrix4x4F64; 2]>,

    /// Each eye's clip matrix as of the last [`prepare`](Self::prepare).
    next: [TyMatrix4x4F64; 2],

    /// The most frames the history weighs as much as. A pixel takes at
    /// least one part in one more than them from the new frame.
    counted: f64,

    /// Whether a pass drew the eyes of the last
    /// [`prepare`](Self::prepare).
    drawn: Cell<bool>,
}

/// What a [`ViewHistory`] draws through, which histories of one view share.
#[derive(Clone)]
struct HistoryPipelines {
    /// The target's format.
    format: TextureFormat,

    /// The kind of background of the scene's sky and whether the scene
    /// glows, for a scene with a sky.
    sky: Option<(SkyBackgroundKind, bool)>,

    /// What each pass binds.
    layout: BindGroupLayout,

    sampler: Sampler,

    pipeline: RenderPipeline,
}

/// `view_history.wgsl`'s `Kept`.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Kept {
    back: [[f32; 16]; 2],

    texel: [f32; 2],

    scene: [f32; 2],

    shift: [f32; 2],

    fresh: f32,

    /// What fills the WGSL struct out to its size.
    pad: f32,
}

impl ViewHistory {
    /// How many frames of a still view a history draws before each pixel
    /// holds two rounds of the eyes' shifts.
    pub const SETTLED: u32 = 2 * SHIFTS;

    /// The depth of the nearest depth code and the octaves of depth the
    /// codes span, for a scene `across` wide whose finest cell spans
    /// `finest`. A hit's alpha holds its depth's code, which
    /// [`box_view_shader`](fn@crate::box_view_shader) takes.
    pub fn codes(finest: f64, across: f64) -> [f32; 2] {
        let near = finest * NEAREST;
        let octaves = (across * FARTHEST / near).log2();

        // A scene with no box has no depth to code.
        if !octaves.is_finite() {
            return [1.0; 2];
        }

        [near as f32, octaves.max(1.0) as f32]
    }

    /// The width and height of the scene a history's boxes draw to for a
    /// target `size` wide and high: `part` of each, rounded up. Errors
    /// unless the part is over 0 and at most 1.
    pub fn scene_size(size: [u32; 2], part: f64) -> Result<[u32; 2]> {
        if !(part > 0.0 && part <= 1.0) {
            return Err(Error::HistoryPart { part });
        }

        Ok(size.map(|side| (f64::from(side) * part).ceil() as u32))
    }

    /// The history of a view whose two-layer target of `format` has the
    /// width and height `size`.
    ///
    /// # Arguments
    ///
    /// 1. `scene_size`: the scene's width and height, the most the view's
    ///    boxes draw at, as [`scene_size`](Self::scene_size) gives them
    /// 2. `codes`: the depth codes, as [`codes`](Self::codes) gives them
    /// 3. `sky`: for a scene with a sky, its uniform buffer and the sky as
    ///    `box_sky.wgsl` reads them, and the halo, a layer an eye, for a scene
    ///    that glows
    pub fn new(
        device: &Device,
        cache: Option<&PipelineCache>,
        format: TextureFormat,
        size: [u32; 2],
        scene_size: [u32; 2],
        codes: [f32; 2],
        sky: Option<(&Buffer, &ViewSky, Option<&TextureView>)>,
    ) -> Self {
        let eyes = BindGroupLayoutEntry {
            binding: 1,
            visibility: ShaderStages::FRAGMENT,
            ty: BindingType::Texture {
                sample_type: TextureSampleType::Float { filterable: true },
                view_dimension: TextureViewDimension::D2Array,
                multisampled: false,
            },
            count: None,
        };

        let buffer = |binding, ty| BindGroupLayoutEntry {
            binding,
            visibility: ShaderStages::FRAGMENT,
            ty: BindingType::Buffer {
                ty,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };

        let mut entries = vec![
            buffer(0, BufferBindingType::Uniform),
            eyes,
            BindGroupLayoutEntry { binding: 2, ..eyes },
            BindGroupLayoutEntry {
                binding: 3,
                visibility: ShaderStages::FRAGMENT,
                ty: BindingType::Sampler(SamplerBindingType::Filtering),
                count: None,
            },
        ];

        if let Some((_, sky, halo)) = sky {
            entries.extend([
                buffer(4, BufferBindingType::Uniform),
                buffer(5, BufferBindingType::Storage { read_only: true }),
            ]);

            if halo.is_some() {
                entries.push(BindGroupLayoutEntry { binding: 6, ..eyes });
            }

            entries.extend(sky.background_layout(7));
        }

        let layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("history"),
            entries: &entries,
        });

        let sampler = device.create_sampler(&SamplerDescriptor {
            label: Some("history"),
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..SamplerDescriptor::default()
        });

        let [near, octaves] = codes;

        let source = format!(
            "const DEPTH_NEAR: f32 = {near:?};\nconst DEPTH_OCTAVES: f32 = {octaves:?};\n\
             const SKY: bool = {};\n{}\n{}",
            sky.is_some(),
            match sky {
                Some((_, sky, halo)) => [
                    include_str!("tonemap.wgsl"),
                    include_str!("halo_over.wgsl"),
                    include_str!("box_sky.wgsl"),
                    SKIED,
                    if halo.is_some() { HALOED } else { UNHALOED },
                    &ViewSky::background_wgsl(sky.kind(), 7),
                ]
                .concat(),
                None => SKYLESS.to_owned(),
            },
            include_str!("view_history.wgsl")
        );

        let module = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("history"),
            source: ShaderSource::Wgsl(source.into()),
        });

        let pipeline_layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("history"),
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });

        let written = |format| {
            Some(ColorTargetState {
                format,
                blend: None,
                write_mask: ColorWrites::ALL,
            })
        };

        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("history"),
            layout: Some(&pipeline_layout),
            vertex: VertexState {
                module: &module,
                entry_point: Some("corner"),
                compilation_options: PipelineCompilationOptions::default(),
                buffers: &[],
            },
            primitive: PrimitiveState::default(),
            depth_stencil: None,
            multisample: MultisampleState::default(),
            fragment: Some(FragmentState {
                module: &module,
                entry_point: Some("settle"),
                compilation_options: PipelineCompilationOptions::default(),
                targets: &[written(format), written(FORMAT)],
            }),
            multiview_mask: ViewTarget::EYES,
            cache,
        });

        let pipelines = HistoryPipelines {
            format,
            sky: sky.map(|(_, sky, halo)| (sky.kind(), halo.is_some())),
            layout,
            sampler,
            pipeline,
        };

        Self::with_pipelines(device, size, scene_size, sky, pipelines)
    }

    /// A history of the same target format, depth codes, and sky, which
    /// shares the history's pipelines. `size`, `scene_size`, and `sky` are
    /// as [`new`](Self::new) takes them. Panics if `sky` differs from the
    /// history's in whether it holds a sky, its kind of background, or its
    /// glow.
    pub fn share(
        &self,
        device: &Device,
        size: [u32; 2],
        scene_size: [u32; 2],
        sky: Option<(&Buffer, &ViewSky, Option<&TextureView>)>,
    ) -> Self {
        Self::with_pipelines(device, size, scene_size, sky, self.pipelines.clone())
    }

    fn with_pipelines(
        device: &Device,
        size: [u32; 2],
        scene_size: [u32; 2],
        sky: Option<(&Buffer, &ViewSky, Option<&TextureView>)>,
        pipelines: HistoryPipelines,
    ) -> Self {
        assert_eq!(
            sky.map(|(_, sky, halo)| (sky.kind(), halo.is_some())),
            pipelines.sky,
            "a shared history has the first's kind of sky and glow"
        );

        let format = pipelines.format;
        let HistoryPipelines {
            layout, sampler, ..
        } = &pipelines;

        let texture = |label, size, format, usage| {
            eye_texture(device, label, size, format, usage)
                .create_view(&TextureViewDescriptor::default())
        };

        let sampled = TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT;
        let scene = texture("history scene", scene_size, format, sampled);
        let depth = texture(
            "history depth",
            scene_size,
            BoxView::DEPTH,
            TextureUsages::RENDER_ATTACHMENT,
        );

        let values = device.create_buffer(&BufferDescriptor {
            label: Some("history"),
            size: size_of::<Kept>() as u64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let held = [(); 2].map(|()| {
            let read = texture("history", size, FORMAT, sampled);

            let mut entries = vec![
                BindGroupEntry {
                    binding: 0,
                    resource: values.as_entire_binding(),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::TextureView(&scene),
                },
                BindGroupEntry {
                    binding: 2,
                    resource: BindingResource::TextureView(&read),
                },
                BindGroupEntry {
                    binding: 3,
                    resource: BindingResource::Sampler(sampler),
                },
            ];

            if let Some((view, sky, halo)) = sky {
                entries.extend([
                    BindGroupEntry {
                        binding: 4,
                        resource: view.as_entire_binding(),
                    },
                    BindGroupEntry {
                        binding: 5,
                        resource: sky.words.as_entire_binding(),
                    },
                ]);

                if let Some(halo) = halo {
                    entries.push(BindGroupEntry {
                        binding: 6,
                        resource: BindingResource::TextureView(halo),
                    });
                }

                entries.extend(sky.background_bindings(7));
            }

            let bound = device.create_bind_group(&BindGroupDescriptor {
                label: Some("history"),
                layout,
                entries: &entries,
            });

            (read, bound)
        });

        ViewHistory {
            scene,
            depth,
            held,
            pipelines,
            values,
            size,
            room: scene_size,
            scene_size,
            read: 0,
            shift: 0,
            last: None,
            next: [TyMatrix4x4F64::IDENTITY; 2],
            counted: 0.0,
            drawn: Cell::new(false),
        }
    }

    /// What a frame's boxes draw to, a layer an eye, in the target's
    /// format. A pass that clears it clears its alpha to zero.
    pub fn scene(&self) -> &TextureView {
        &self.scene
    }

    /// The depth a frame's boxes draw with, at the
    /// [`scene`](Self::scene)'s size.
    pub fn depth(&self) -> &TextureView {
        &self.depth
    }

    /// The width and height of the [`scene`](Self::scene).
    pub fn room(&self) -> [u32; 2] {
        self.room
    }

    /// Sets the width and height the next frames' boxes draw at, from the
    /// scene's first pixel. The history keeps what it holds. Panics unless
    /// the scene holds that many pixels each way and at least one.
    pub fn draw_at(&mut self, scene_size: [u32; 2]) {
        assert!(
            (0..2).all(|side| (1..=self.room[side]).contains(&scene_size[side])),
            "a frame's boxes draw within the scene"
        );

        self.scene_size = scene_size;
    }

    /// Readies the next [`settle`](Self::settle) for `eyes`, perspective
    /// views. Returns the matrix that shifts the frame's eyes, which the
    /// frame's boxes draw through after each eye's clip matrix.
    pub fn prepare(&mut self, queue: &Queue, eyes: &[ViewEye; 2]) -> TyMatrix4x4F64 {
        // The eyes of a frame no pass drew left no history.
        if self.drawn.replace(false) {
            self.last = Some(self.next);
            self.read = 1 - self.read;
            self.shift = (self.shift + 1) % SHIFTS;
            self.counted += 1.0;
        }

        self.next = eyes.map(|eye| eye.world_to_clip);

        let shift = shift_of(self.shift, self.scene_size);
        let last = self.last.unwrap_or(self.next);
        let back = [0, 1].map(|eye| back_of(last[eye], &eyes[eye]));

        let still = TyMatrix4x4F64::from_diagonal([1.0, 1.0, ViewEye::NEAR, 1.0].into());
        let rests = back.iter().all(|back| back.abs_diff_eq(still, STILL));

        self.counted = (self.counted).min(if rests { RESTING } else { MOVING });

        let kept = Kept {
            back: back.map(|back| back.to_cols_array().map(|value| value as f32)),
            texel: self.size.map(|side| 1.0 / side as f32),
            scene: self.scene_size.map(|side| side as f32),
            // A clip point spans the scene from -1 to 1 with +Y up.
            shift: [shift.w_axis.x / 2.0, -shift.w_axis.y / 2.0].map(|part| part as f32),
            fresh: (1.0 / (self.counted + 1.0)) as f32,
            pad: 0.0,
        };

        queue.write_buffer(&self.values, 0, bytemuck::bytes_of(&kept));

        shift
    }

    /// Encodes the pass that mixes the [`scene`](Self::scene) with the
    /// history into `eyes`, a view's two-layer target.
    pub fn settle(&self, encoder: &mut CommandEncoder, eyes: &TextureView) {
        let (_, bound) = &self.held[self.read];
        let (next, _) = &self.held[1 - self.read];

        // The pass writes every pixel of both.
        let written = |view| {
            Some(RenderPassColorAttachment {
                view,
                depth_slice: None,
                resolve_target: None,
                ops: Operations {
                    load: LoadOp::Clear(Color::BLACK),
                    store: StoreOp::Store,
                },
            })
        };

        let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
            label: Some("history"),
            color_attachments: &[written(eyes), written(next)],
            multiview_mask: ViewTarget::EYES,
            ..RenderPassDescriptor::default()
        });

        pass.set_pipeline(&self.pipelines.pipeline);
        pass.set_bind_group(0, bound, &[]);
        pass.draw(0..3, 0..1);

        self.drawn.set(true);
    }
}

/// The matrix of shift `shift`, which moves a clip point by a part of a
/// pixel of a `size` scene: a point of the Halton sequence over bases 2
/// and 3, about the pixel's center. The shifts spread evenly over a pixel
/// across any run of frames.
fn shift_of(shift: u32, size: [u32; 2]) -> TyMatrix4x4F64 {
    let part = |base: u32| {
        let mut index = shift + 1;
        let mut share = 1.0;
        let mut part = 0.0;

        while index > 0 {
            share /= f64::from(base);
            part += share * f64::from(index % base);
            index /= base;
        }

        part - 0.5
    };

    // A clip point moves across by its w times the part.
    let mut moved = TyMatrix4x4F64::IDENTITY;

    moved.w_axis.x = 2.0 * part(2) / f64::from(size[0]);
    moved.w_axis.y = 2.0 * part(3) / f64::from(size[1]);

    moved
}

/// `view_history.wgsl`'s `Kept::back` for `eye`, whose clip matrix was
/// `last`. The history holds a point where the last frame's eye saw it
/// with no shift, which keeps a still eye's pixel on its history's.
///
/// An eye's clip matrix gives every point the near plane's depth as its z.
/// That z over a clip point's w is the plane's depth over the point's. The
/// matrix here takes one over the point's depth in its place.
fn back_of(last: TyMatrix4x4F64, eye: &ViewEye) -> TyMatrix4x4F64 {
    // Both matrices take points from the eye, which keeps the inverse
    // exact far from the world's origin.
    let from_eye = TyMatrix4x4F64::from_translation(eye.position);
    let mut back = last * from_eye * (eye.world_to_clip * from_eye).inverse();

    back.z_axis *= ViewEye::NEAR;

    back
}

#[cfg(test)]
mod tests {
    use crate::{
        Error, ViewEye,
        view_history::{SHIFTS, ViewHistory, back_of, shift_of},
    };
    use ty_math::{TyMatrix4x4F64, TyQuaternionF64, TyVector3F64};

    #[test]
    fn a_scene_takes_a_part_of_each_side_rounded_up() {
        let scene = |size, part| ViewHistory::scene_size(size, part).ok();

        assert_eq!(scene([1680, 1760], 1.0), Some([1680, 1760]));
        assert_eq!(scene([1680, 1760], 0.5), Some([840, 880]));
        assert_eq!(scene([766, 478], 0.7), Some([537, 335]));
        assert_eq!(scene([3, 1], 0.01), Some([1, 1]));

        for part in [0.0, -0.5, 1.01, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                ViewHistory::scene_size([8, 8], part),
                Err(Error::HistoryPart { .. })
            ));
        }
    }

    #[test]
    fn the_shifts_spread_over_a_pixel() {
        let size = [200, 100];

        // Each shift as parts of a pixel.
        let parts: Vec<[f64; 2]> = (0..SHIFTS)
            .map(|frame| {
                let shift = shift_of(frame, size);

                [shift.w_axis.x * 100.0, shift.w_axis.y * 50.0]
            })
            .collect();

        for axis in 0..2 {
            assert!(parts.iter().all(|part| part[axis].abs() < 0.5));

            // The shifts center on the pixel's center.
            let mean: f64 = parts.iter().map(|part| part[axis]).sum::<f64>() / f64::from(SHIFTS);

            assert!(mean.abs() < 0.05);
        }

        // A half of the frames falls in each half of the pixel, and no two
        // frames share a shift.
        assert_eq!(parts.iter().filter(|part| part[0] < 0.0).count(), 8);
        assert!((1..parts.len()).all(|at| !parts[..at].contains(&parts[at])));
    }

    #[test]
    fn a_point_goes_back_to_where_the_last_frame_showed_it() {
        let eye = |position: TyVector3F64, turn: f64| {
            ViewEye::new(
                position,
                TyQuaternionF64::from_rotation_y(turn),
                -1.0,
                1.0,
                1.0,
                -1.0,
            )
        };

        let last = eye(TyVector3F64::new(5000.0, 80.0, 5000.0), 0.3).world_to_clip;
        let next = eye(TyVector3F64::new(5000.2, 80.1, 4999.9), 0.31);
        let back = back_of(last, &next);
        let next = next.world_to_clip;

        // A point as this frame's eye sees it.
        let point = TyVector3F64::new(4990.0, 75.0, 4960.0).extend(1.0);
        let clip = next * point;
        let pixel = (clip / clip.w).truncate().truncate();

        // The history holds the point where the last eye saw it.
        let held = last * point;
        let was = back * pixel.extend(1.0 / clip.w).extend(1.0);

        assert!(((was / was.w).truncate() - (held / held.w).truncate()).length() < 1e-9);

        // `was.w` holds the depth then over the depth now.
        assert!((was.w - held.w / clip.w).abs() < 1e-9);

        // A point at no depth goes back by the eye's turn alone.
        let far = TyVector3F64::new(-0.3, 0.1, -1.0).extend(0.0);
        let clip = next * far;
        let held = last * far;
        let was = back
            * (clip / clip.w)
                .truncate()
                .truncate()
                .extend(0.0)
                .extend(1.0);

        assert!(((was / was.w).truncate() - (held / held.w).truncate()).length() < 1e-9);
    }

    #[test]
    fn a_still_eye_keeps_each_pixel_on_its_history() {
        let eye = ViewEye::new(
            TyVector3F64::new(1340.0, 120.0, 1310.0),
            TyQuaternionF64::from_rotation_y(0.8),
            -1.2,
            1.1,
            0.9,
            -1.0,
        );

        let back = back_of(eye.world_to_clip, &eye);
        let still = TyMatrix4x4F64::from_diagonal([1.0, 1.0, ViewEye::NEAR, 1.0].into());

        assert!(back.abs_diff_eq(still, 1e-9));
    }

    #[test]
    fn the_codes_span_a_scene_from_a_part_of_a_cell() {
        // A 5 km valley of 2 m cells, about 7.4 km from corner to corner.
        let [near, octaves] = ViewHistory::codes(2.0, 7400.0);

        assert_eq!(near, 2.0 / 4096.0);
        assert!((f64::from(near) * f64::from(octaves).exp2() - 29_600.0).abs() < 1.0);

        // The codes of a scene narrower than their nearest depth still span
        // an octave.
        assert_eq!(ViewHistory::codes(1.0, 1.0e-5), [1.0 / 4096.0, 1.0]);

        // A scene with no box takes codes a shader can hold.
        assert_eq!(ViewHistory::codes(0.0, f64::NEG_INFINITY), [1.0, 1.0]);
    }
}
