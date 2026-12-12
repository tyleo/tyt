use crate::{
    CpuTimes, Error, EyeSwapchain, FrameTimes, GalleryInput, PinWatch, Result, RunOptions,
    XrFrames, XrGpu, XrSystem, probe_focal_lengths, probe_session, probe_visibility_mask,
};
use openxr::{
    CompositionLayerProjection, CompositionLayerProjectionView, Duration as XrDuration,
    EnvironmentBlendMode, Event, EventDataBuffer, FrameWaiter, Posef, ReferenceSpaceType, Session,
    SessionState, Space, Time, ViewConfigurationType, ViewStateFlags, Vulkan as XrVulkan,
};
use std::{path::Path, time::Instant};
use voxrender::RenderBloom;
use voxrender_bench::{
    BoxView, Error as BenchError, FrameBudget, HeadsetEye, HeadsetStand, HeadsetView, LateFrames,
    ModelGallery, TileScene, ViewOptions, ViewTarget, bench_scene, eye_texture,
};
use wgpu::{CommandEncoderDescriptor, Device, TextureUsages, TextureView, TextureViewDescriptor};

/// The display rate the app asks for and the frame budget assumes.
const REFRESH_RATE: f32 = 90.0;

/// The directory of the gallery's models within the app's files.
const MODELS: &str = "models";

/// The directory of the gallery's test models within the app's files.
const TESTS: &str = "tests";

/// The model the gallery opens with when its directory holds it and no
/// property picks another, as a path within the directory.
const FIRST: &str = "valley-5km/valley-5km.voxjz";

/// The detail a gallery's models draw at while no property sets one.
const DETAIL: f64 = 1.4;

/// The part of the eyes' width and height a gallery's frames draw at under
/// its history while no property sets one.
const HISTORY_SCALE: f64 = 0.7;

/// The most part a gallery's budget raises a frame to while no property
/// sets one.
const HISTORY_MOST: f64 = 1.0;

/// The least part a gallery's budget cuts a frame to while no property
/// sets one.
const HISTORY_LEAST: f64 = 0.5;

/// The least a gallery's budget lowers the detail to while no property
/// sets it.
const DETAIL_LEAST: f64 = 1.0;

/// The most a gallery's budget raises the detail to while no property sets
/// it.
const DETAIL_MOST: f64 = 3.0;

/// The milliseconds of GPU time a gallery's budget aims a frame at while
/// no property sets them. The rest of a frame at [`REFRESH_RATE`] leaves
/// the runtime's compositor its time and a game's draws room.
const GPU_AIM: f64 = 7.0;

/// The frames between two logs of a gallery's budget.
const BUDGET_FRAMES: u32 = 600;

/// The late frames of a [`LATE_WINDOW`] that cut a gallery's budget at once
/// while no property sets them.
const LATE_FRAMES: usize = 3;

/// The last frames a gallery's budget watches for [`LATE_FRAMES`] while no
/// property sets them.
const LATE_WINDOW: usize = 45;

/// An OpenXR session that runs B0's session probes. Each frame draws a
/// scene's view or a gallery's model.
pub struct XrApp {
    // Fields drop in order, so the OpenXR handles go before the Vulkan
    // device they use.
    swapchain: EyeSwapchain,

    frame_times: Option<FrameTimes>,

    work: FrameWork,

    space: Space,

    frames: XrFrames,

    frame_waiter: FrameWaiter,

    session: Session<XrVulkan>,

    running: bool,

    eye_probes_pending: bool,

    /// The views the frames draw: the eyes, or the eyes and their inset.
    view_type: ViewConfigurationType,

    events: EventDataBuffer,

    xr: XrSystem,

    gpu: XrGpu,
}

impl XrApp {
    /// Opens a session on `gpu` and the eyes' swapchain. The frames run what
    /// `options` picks. A gallery shows the models under `files`, the app's
    /// files directory.
    pub fn new(xr: XrSystem, gpu: XrGpu, options: &RunOptions, files: &Path) -> Result<Self> {
        let shelf = if options.tests {
            Some(TESTS)
        } else {
            options.models.then_some(MODELS)
        };

        // A bench scene's records time both eyes alone. A gallery draws
        // the foveated inset unless a property turns it off.
        let insets = options.insets.unwrap_or(shelf.is_some());

        let view_type = if insets {
            ViewConfigurationType::PRIMARY_STEREO_WITH_FOVEATED_INSET
        } else {
            ViewConfigurationType::PRIMARY_STEREO
        };

        let view_types = xr
            .instance
            .enumerate_view_configurations(xr.system)
            .map_err(Error::Xr)?;

        if !view_types.contains(&view_type) {
            return Err(Error::NoInsets);
        }

        let blend_modes = xr
            .instance
            .enumerate_environment_blend_modes(xr.system, view_type)
            .map_err(Error::Xr)?;

        if !blend_modes.contains(&EnvironmentBlendMode::OPAQUE) {
            return Err(Error::NoOpaqueBlend);
        }

        // SAFETY: `session_info` holds the live handles of `gpu`, which the
        // session drops before. The runtime uses the queue among them only
        // inside calls that `XrFrames` and `EyeSwapchain` make while they
        // hold the queue's gate.
        let (session, frame_waiter, frame_stream) = unsafe {
            xr.instance
                .create_session::<XrVulkan>(xr.system, &gpu.session_info)
        }
        .map_err(Error::Xr)?;

        let space = session
            .create_reference_space(ReferenceSpaceType::LOCAL, Posef::IDENTITY)
            .map_err(Error::Xr)?;

        probe_session(&xr, &session)?;

        if xr.instance.exts().fb_display_refresh_rate.is_some() {
            let rates = session
                .enumerate_display_refresh_rates()
                .map_err(Error::Xr)?;

            if rates.contains(&REFRESH_RATE) {
                session
                    .request_display_refresh_rate(REFRESH_RATE)
                    .map_err(Error::Xr)?;
            } else {
                log::info!("b0 refresh rate {REFRESH_RATE} unavailable");
            }
        }

        let frame_times = FrameTimes::new(&xr, &session)?;
        let swapchain = EyeSwapchain::new(&xr, &gpu, &session, view_type, options.scale)?;

        let width = u32::try_from(swapchain.extent.width).expect("an eye's width is positive");
        let height = u32::try_from(swapchain.extent.height).expect("an eye's height is positive");

        // A bench scene's records time every voxel at every pixel, with no
        // history. A gallery keeps a history unless a property turns it
        // off.
        let (detail, history_scale) = if shelf.is_some() {
            (DETAIL, HISTORY_SCALE)
        } else {
            (0.0, 1.0)
        };

        let detail = options.detail.unwrap_or(detail);

        let history = (options.history.unwrap_or(shelf.is_some()))
            .then(|| options.history_scale.unwrap_or(history_scale));

        // A budget needs the runtime's count of the app's GPU time.
        let rungs = (frame_times.is_some() && shelf.is_some()).then(|| {
            let parts = history.map_or([1.0; 3], |start| {
                [
                    options.history_most.unwrap_or(HISTORY_MOST.max(start)),
                    start,
                    options.history_least.unwrap_or(HISTORY_LEAST.min(start)),
                ]
            });

            // A gallery with no detail keeps no coarser copy to draw.
            let coarsest = if detail > 0.0 {
                DETAIL_MOST.max(detail)
            } else {
                0.0
            };

            let details = [
                options.detail_least.unwrap_or(DETAIL_LEAST.min(detail)),
                detail,
                options.detail_most.unwrap_or(coarsest),
            ];

            (parts, details)
        });

        let drawn = ViewOptions {
            page_bytes: None,
            detail,
            insets,
            eyes_detail: options.eyes_detail,
            turn_slack: options.turn_slack.unwrap_or(ViewOptions::TURN_SLACK),
            // A budget's views hold the pixels of its best rung.
            history: history.map(|start| rungs.map_or(start, |([most, ..], _)| most)),
        };

        let budget = rungs
            .map(|(parts, details)| {
                let aim = options.gpu_aim.unwrap_or(GPU_AIM);
                let late = options.late_frames.unwrap_or(LATE_FRAMES);
                let window = options.late_window.unwrap_or(LATE_WINDOW);

                log::info!(
                    "budget: {aim} ms on the GPU, parts {parts:?}, details {details:?}, {late} \
                     late frames of {window}"
                );

                let late = LateFrames::new(late, window).map_err(Error::Bench)?;

                Budget::new(aim, parts, details, history.is_some(), late).map(Box::new)
            })
            .transpose()?;

        let work = if let Some(shelf) = shelf {
            let directory = files.join(shelf);

            let first = options
                .model
                .as_deref()
                .or_else(|| directory.join(FIRST).is_file().then_some(FIRST));

            let gallery = ModelGallery::new(
                &gpu.device,
                &gpu.queue,
                &directory,
                first,
                swapchain.format,
                [width, height],
                drawn,
            )
            .map_err(Error::Bench)?;

            log::info!("models {} under {shelf}", gallery.count());

            FrameWork::Models {
                gallery: Box::new(gallery),
                input: GalleryInput::new(&xr, &session)?,
                depths: eye_depths(&gpu.device, &swapchain, width, height),
                last: None,
                tour: options.tour,
                landed: None,
                budget,
                pin: PinWatch::default(),
                prepared: CpuTimes::new("gallery prepare"),
            }
        } else {
            let render_scene = bench_scene(&options.view)
                .ok_or_else(|| Error::Bench(BenchError::NoScene(options.view.clone())))?;

            let (_, view) = render_scene
                .iter_views()
                .next()
                .ok_or(Error::Bench(BenchError::NoView))?;

            let stand = HeadsetStand::at_view(view);

            let glass = BoxView::draws_glass(&gpu.device);

            let tiles =
                TileScene::of(&render_scene, glass, drawn.detail > 0.0).map_err(Error::Bench)?;

            let boxes = BoxView::new(
                &gpu.device,
                &gpu.queue,
                &tiles,
                RenderBloom::default(),
                swapchain.format,
                [width, height],
                &drawn,
            )
            .map_err(Error::Bench)?;

            FrameWork::View {
                view: Box::new(HeadsetView::new(boxes, stand)),
                depths: eye_depths(&gpu.device, &swapchain, width, height),
                walk: options.walk.map(|speed| (speed, stand)),
                frames: 0,
                prepared: CpuTimes::new("view prepare"),
            }
        };

        Ok(XrApp {
            swapchain,
            frame_times,
            work,
            space,
            frames: XrFrames::new(frame_stream, gpu.queue.clone()),
            frame_waiter,
            session,
            running: false,
            eye_probes_pending: false,
            view_type,
            events: EventDataBuffer::new(),
            xr,
            gpu,
        })
    }

    /// Whether the session is between begin and end, when frames run.
    pub fn running(&self) -> bool {
        self.running
    }

    /// Handles the runtime's pending events. Returns false once the session
    /// exits.
    pub fn poll(&mut self) -> Result<bool> {
        while let Some(event) = self
            .xr
            .instance
            .poll_event(&mut self.events)
            .map_err(Error::Xr)?
        {
            match event {
                Event::SessionStateChanged(changed) => {
                    let session_state = changed.state();

                    log::info!("session {session_state:?}");

                    match session_state {
                        SessionState::READY => {
                            self.session.begin(self.view_type).map_err(Error::Xr)?;
                            self.running = true;
                        }

                        SessionState::FOCUSED => self.eye_probes_pending = true,

                        SessionState::STOPPING => {
                            self.session.end().map_err(Error::Xr)?;
                            self.running = false;
                        }

                        SessionState::EXITING | SessionState::LOSS_PENDING => return Ok(false),

                        _ => {}
                    }
                }

                Event::VisibilityMaskChangedKHR(_) => self.eye_probes_pending = true,

                Event::DisplayRefreshRateChangedFB(changed) => {
                    log::info!(
                        "b0 refresh rate: {} to {}",
                        changed.from_display_refresh_rate(),
                        changed.to_display_refresh_rate()
                    );
                }

                Event::InstanceLossPending(_) => return Ok(false),

                _ => {}
            }
        }

        Ok(true)
    }

    /// Waits for and submits the next frame, which draws only when the
    /// runtime shows it and tracks the head.
    pub fn frame(&mut self) -> Result<()> {
        let state = self.frame_waiter.wait().map_err(Error::Xr)?;
        let frame = self.frames.begin(state.predicted_display_time)?;

        if let FrameWork::Models {
            budget: Some(budget),
            ..
        } = &mut self.work
        {
            budget.shown(state.predicted_display_time, state.predicted_display_period);
        }

        let (view_flags, eyes) = self
            .session
            .locate_views(self.view_type, state.predicted_display_time, &self.space)
            .map_err(Error::Xr)?;

        // A projection layer needs real orientations, which tracking lacks
        // until it starts.
        if !state.should_render || !view_flags.contains(ViewStateFlags::ORIENTATION_VALID) {
            return frame.end(&[]);
        }

        if self.eye_probes_pending {
            probe_visibility_mask(&self.xr, &self.session, self.view_type, &eyes)?;
            probe_focal_lengths(&self.xr, self.view_type, &eyes)?;
            self.eye_probes_pending = false;
        }

        let image = self.swapchain.acquire()?;

        let mut encoder = self
            .gpu
            .device
            .create_command_encoder(&CommandEncoderDescriptor {
                label: Some("frame"),
            });

        let headset_eye = |eye: usize| {
            let pose = eyes[eye].pose;
            let fov = eyes[eye].fov;

            HeadsetEye {
                position: [pose.position.x, pose.position.y, pose.position.z],
                rotation: [
                    pose.orientation.x,
                    pose.orientation.y,
                    pose.orientation.z,
                    pose.orientation.w,
                ],
                tangents: [
                    fov.angle_left.tan(),
                    fov.angle_right.tan(),
                    fov.angle_up.tan(),
                    fov.angle_down.tan(),
                ],
            }
        };

        // A foveated inset's views follow the eyes.
        let headset_eyes = [0, 1].map(headset_eye);
        let insets = (eyes.len() > 2).then(|| [2, 3].map(headset_eye));

        match &mut self.work {
            FrameWork::View {
                view,
                walk,
                frames,
                prepared,
                ..
            } => {
                // Each run of the app draws the same views because a walk
                // steps by frames drawn.
                if let Some((speed, from)) = *walk {
                    let seconds = f64::from(*frames) / f64::from(REFRESH_RATE);

                    view.stand = from.walked(&headset_eyes, seconds, speed);
                }

                *frames += 1;

                let start = Instant::now();

                view.prepare(self.gpu.queue.ungated(), &headset_eyes, insets.as_ref());
                prepared.count(start);
            }

            FrameWork::Models {
                gallery,
                input,
                last,
                tour,
                landed,
                budget,
                pin,
                prepared,
                ..
            } => {
                let now = Instant::now();

                let seconds = last
                    .replace(now)
                    .map_or(0.0, |last| (now - last).as_secs_f64());

                let mut controls = input.read(&self.session, &headset_eyes, seconds)?;

                // A tour steps on once its model has shown for its time.
                if let (Some(tour), Some(since)) = (*tour, *landed)
                    && (now - since).as_secs_f64() >= tour
                {
                    controls.step = 1;
                    *landed = None;
                }

                let pinned = pin.watch(gallery, &headset_eyes)?;

                if let Some(budget) = budget {
                    // A stand that jumps shows a view the budget has timed
                    // no frame of.
                    if controls.resize || controls.reset || pinned {
                        budget.restart();
                    }

                    budget.cut(gallery)?;
                }

                let start = Instant::now();
                let line = gallery.prepare(&controls, &headset_eyes, insets.as_ref(), seconds);

                prepared.count(start);

                if let Some(line) = line {
                    log::info!("models {line}");

                    *landed = Some(now);

                    // A load that ended may have landed a model.
                    if let Some(budget) = budget {
                        budget.restart();
                    }
                }
            }
        }

        let (FrameWork::View { depths, .. } | FrameWork::Models { depths, .. }) = &self.work;

        let targets: Vec<_> = (image.views().iter().zip(depths))
            .map(|(color, depth)| ViewTarget { color, depth })
            .collect();

        match &self.work {
            FrameWork::View { view, .. } => view.encode(&mut encoder, &targets, view.sky()),
            FrameWork::Models { gallery, .. } => gallery.encode(&mut encoder, &targets),
        }

        self.gpu.queue.submit([encoder.finish()]);
        image.release()?;

        let projection_views: Vec<_> = eyes
            .iter()
            .zip(0..)
            .map(|(eye, layer)| {
                CompositionLayerProjectionView::new()
                    .pose(eye.pose)
                    .fov(eye.fov)
                    .sub_image(self.swapchain.sub_image(layer))
            })
            .collect();

        frame.end(&[&CompositionLayerProjection::new()
            .space(&self.space)
            .views(&projection_views)])?;

        let app_gpu = match &mut self.frame_times {
            Some(frame_times) => frame_times.sample(&self.session)?,
            None => None,
        };

        if let (
            Some(milliseconds),
            FrameWork::Models {
                budget: Some(budget),
                ..
            },
        ) = (app_gpu, &mut self.work)
        {
            budget.timed(milliseconds);
        }

        Ok(())
    }
}

/// What each frame draws.
enum FrameWork {
    /// A scene's view, drawn into the eyes each frame.
    View {
        view: Box<HeadsetView>,

        /// Each pair of eyes' depth, one layer an eye.
        depths: Vec<TextureView>,

        /// A walk's meters a second and the stand it starts from.
        walk: Option<(f64, HeadsetStand)>,

        /// The frames drawn.
        frames: u32,

        /// The time each frame spends readying the view on the CPU.
        prepared: CpuTimes,
    },

    /// A gallery's model, drawn into the eyes each frame. The app logs each
    /// model as it lands on `models` lines.
    Models {
        gallery: Box<ModelGallery>,

        input: GalleryInput,

        /// Each pair of eyes' depth, one layer an eye.
        depths: Vec<TextureView>,

        /// When the last frame ran.
        last: Option<Instant>,

        /// The seconds a model shows before the gallery steps on by itself.
        tour: Option<f64>,

        /// When the model in view landed, until a tour steps on from it.
        landed: Option<Instant>,

        /// What fits the frames to their time on the GPU, where the
        /// runtime counts that time.
        budget: Option<Box<Budget>>,

        pin: PinWatch,

        /// The time each frame spends readying the gallery on the CPU.
        prepared: CpuTimes,
    },
}

/// A gallery's budget with what the app logs of it.
struct Budget {
    budget: FrameBudget,

    /// Whether the gallery's views keep a history, whose part the budget
    /// sets.
    history: bool,

    /// The runtime's count of the app's GPU time as of the last frame.
    counted: Option<f64>,

    late: LateFrames,

    /// The frames since the last log.
    frames: u32,

    /// The sums of those frames' parts and of their details.
    sums: [f64; 2],

    /// The least and the most part among those frames.
    parts: [f64; 2],

    /// The least and the most detail among those frames.
    details: [f64; 2],
}

impl Budget {
    /// The least and the most of a log with no frame yet, which any
    /// frame's value replaces.
    const UNSEEN: [f64; 2] = [f64::INFINITY, f64::NEG_INFINITY];

    /// A budget at its start, as [`FrameBudget::new`] takes its first
    /// three arguments. `history` says whether the gallery's views keep a
    /// history.
    fn new(
        aim: f64,
        parts: [f64; 3],
        details: [f64; 3],
        history: bool,
        late: LateFrames,
    ) -> Result<Self> {
        Ok(Budget {
            budget: FrameBudget::new(aim, parts, details).map_err(Error::Bench)?,
            history,
            counted: None,
            late,
            frames: 0,
            sums: [0.0; 2],
            parts: Self::UNSEEN,
            details: Self::UNSEEN,
        })
    }

    /// Takes the runtime's count of the app's GPU time a frame, as
    /// [`FrameTimes::sample`] returns it. A count that differs from the
    /// last frame's is a new reading, which steps the budget.
    fn timed(&mut self, milliseconds: f64) {
        if self.counted.replace(milliseconds) != Some(milliseconds) {
            self.budget.timed(milliseconds);
        }
    }

    /// Takes when the runtime shows the next frame, where a frame that
    /// keeps up shows a `period` after the one before. Enough late frames
    /// cut the budget at once.
    fn shown(&mut self, at: Time, period: XrDuration) {
        if let Some(milliseconds) = self.late.shown(at.as_nanos(), period.as_nanos()) {
            self.budget.late(milliseconds);

            log::info!(
                "budget: late frames took {milliseconds:.1} ms at least, cut to part {:.4}, \
                 detail {:.2}",
                self.budget.part(),
                self.budget.detail()
            );
        }
    }

    /// Returns the budget to its start for a view it has timed no frame
    /// of.
    fn restart(&mut self) {
        self.budget.restart();
        self.late.restart();
    }

    /// Has `gallery` draw its next frame as the budget's cut says, and logs
    /// the mean, the least, and the most of the part and of the detail
    /// each [`BUDGET_FRAMES`] frames.
    fn cut(&mut self, gallery: &mut ModelGallery) -> Result<()> {
        let part = self.budget.part();
        let detail = self.budget.detail();

        if self.history {
            gallery.draw_at(part).map_err(Error::Bench)?;
        }

        gallery.merge_under(detail).map_err(Error::Bench)?;

        self.frames += 1;
        self.sums[0] += part;
        self.sums[1] += detail;
        self.parts = [self.parts[0].min(part), self.parts[1].max(part)];
        self.details = [self.details[0].min(detail), self.details[1].max(detail)];

        if self.frames == BUDGET_FRAMES {
            let [part, detail] = self.sums.map(|sum| sum / f64::from(BUDGET_FRAMES));

            log::info!(
                "budget over {BUDGET_FRAMES} frames: part {part:.4} from {:.4} to {:.4}, detail \
                 {detail:.2} from {:.2} to {:.2}",
                self.parts[0],
                self.parts[1],
                self.details[0],
                self.details[1]
            );

            self.frames = 0;
            self.sums = [0.0; 2];
            self.parts = Self::UNSEEN;
            self.details = Self::UNSEEN;
        }

        Ok(())
    }
}

/// A view of each of `swapchain`'s pairs of eyes' depth at `width` by
/// `height`, one layer an eye.
fn eye_depths(
    device: &Device,
    swapchain: &EyeSwapchain,
    width: u32,
    height: u32,
) -> Vec<TextureView> {
    let usage = TextureUsages::RENDER_ATTACHMENT;

    (0..swapchain.pairs)
        .map(|_| {
            eye_texture(
                device,
                "eye depth",
                [width, height],
                HeadsetView::DEPTH,
                usage,
            )
            .create_view(&TextureViewDescriptor::default())
        })
        .collect()
}
