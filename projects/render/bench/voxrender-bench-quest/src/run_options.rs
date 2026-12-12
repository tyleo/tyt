use crate::{Error, Result, getprop};

/// The system property that holds the start of the viewed scene's name.
const VIEW: &str = "debug.voxrenderbench.view";

/// The system property that turns on the log of pipeline statistics.
const STATISTICS: &str = "debug.voxrenderbench.statistics";

/// The system property that turns off the gallery of models.
const MODELS: &str = "debug.voxrenderbench.models";

/// The system property that turns on the gallery of test models.
const TESTS: &str = "debug.voxrenderbench.tests";

/// The system property that holds text from the first model's path.
const MODEL: &str = "debug.voxrenderbench.model";

/// The system property that holds the seconds the gallery shows a model.
const TOUR: &str = "debug.voxrenderbench.tour";

/// The system property that holds the meters a second the view's wearer walks.
const WALK: &str = "debug.voxrenderbench.walk";

/// The system property that holds the part of the eyes' recommended size
/// the swapchain takes along each side.
const SCALE: &str = "debug.voxrenderbench.scale";

/// The system property that turns the foveated inset's views on or off.
const INSETS: &str = "debug.voxrenderbench.insets";

/// The system property that holds the eyes' detail under the foveated
/// inset, in multiples of the inset's.
const EYES_DETAIL: &str = "debug.voxrenderbench.eyes_detail";

/// The system property that holds the fewest pixels a voxel spans before
/// a coarser copy of its object draws in its place.
const DETAIL: &str = "debug.voxrenderbench.detail";

/// The system property that turns the views' history on or off.
const HISTORY: &str = "debug.voxrenderbench.history";

/// The system property that holds the part of the swapchain's width and
/// height each frame of a history draws at.
const HISTORY_SCALE: &str = "debug.voxrenderbench.history_scale";

/// The system property that holds the most part of the swapchain's width
/// and height the gallery's budget raises a frame to.
const HISTORY_MOST: &str = "debug.voxrenderbench.history_most";

/// The system property that holds the least part of the swapchain's width
/// and height the gallery's budget cuts a frame to.
const HISTORY_LEAST: &str = "debug.voxrenderbench.history_least";

/// The system property that holds the fewest pixels the gallery's budget
/// lets a voxel span before a coarser copy draws in its place.
const DETAIL_LEAST: &str = "debug.voxrenderbench.detail_least";

/// The system property that holds the most pixels the gallery's budget
/// lets a voxel span before a coarser copy draws in its place.
const DETAIL_MOST: &str = "debug.voxrenderbench.detail_most";

/// The system property that holds the milliseconds of GPU time the
/// gallery's budget aims a frame at.
const GPU_AIM: &str = "debug.voxrenderbench.gpu_aim";

/// The system property that holds the gallery budget's late frames.
const LATE_FRAMES: &str = "debug.voxrenderbench.late_frames";

/// The system property that holds the window the gallery's budget watches
/// for late frames.
const LATE_WINDOW: &str = "debug.voxrenderbench.late_window";

/// The system property that holds the view's turn slack.
const TURN_SLACK: &str = "debug.voxrenderbench.turn_slack";

/// The bench scene the app shows while [`VIEW`] is unset.
const DEFAULT_VIEW: &str = "S1";

/// What the app runs, from the system properties the README's steps set.
pub struct RunOptions {
    /// The start of the name of the bench scene the app shows while no
    /// gallery is on.
    pub view: String,

    /// Whether the app logs the driver's statistics for the view's pipelines.
    pub statistics: bool,

    /// Whether the app shows the gallery of the models in its files in
    /// place of a scene. Defaults to true.
    pub models: bool,

    /// Whether the gallery shows the test models in the app's files in
    /// place of the models.
    pub tests: bool,

    /// Text the path of the gallery's first model holds.
    pub model: Option<String>,

    /// The seconds the gallery shows a model before it steps to the next
    /// with no button pressed.
    pub tour: Option<f64>,

    /// The meters a second the view's wearer walks down the scene and back
    /// with no step taken.
    pub walk: Option<f64>,

    /// The part of the eyes' recommended size the swapchain takes along
    /// each side. Defaults to 1.
    pub scale: f64,

    /// Whether the app draws the runtime's foveated inset: the eyes at half
    /// their pixels over their whole fields of view, and inset views over
    /// their middles at the whole pixels. Unset, a gallery draws the inset
    /// and a bench scene does not.
    pub insets: Option<bool>,

    /// The eyes' detail under the foveated inset, in multiples of the
    /// inset's. Defaults to 1, which picks the inset's coarser copies.
    pub eyes_detail: f64,

    /// The fewest pixels a voxel spans before a coarser copy of its object
    /// draws in its place. At 0, every voxel draws and no object keeps a
    /// copy.
    pub detail: Option<f64>,

    /// Whether each view keeps a history, which mixes a frame's pixels
    /// with what the frames before showed of the same points.
    pub history: Option<bool>,

    /// The part of the swapchain's width and height each frame draws at
    /// under a history, which holds the pixels a frame leaves undrawn. A
    /// gallery's budget starts a model's frames there.
    pub history_scale: Option<f64>,

    /// The most part a gallery's budget raises a frame to.
    pub history_most: Option<f64>,

    /// The least part a gallery's budget cuts a frame to.
    pub history_least: Option<f64>,

    /// The least a gallery's budget lowers the detail to.
    pub detail_least: Option<f64>,

    /// The most a gallery's budget raises the detail to.
    pub detail_most: Option<f64>,

    /// The milliseconds of GPU time a gallery's budget aims a frame at.
    pub gpu_aim: Option<f64>,

    /// The late frames of the last [`late_window`](Self::late_window) that
    /// cut a gallery's budget at once.
    pub late_frames: Option<usize>,

    /// The last frames a gallery's budget watches for late ones.
    pub late_window: Option<usize>,

    /// The view's
    /// [`turn_slack`](voxrender_bench::ViewOptions::turn_slack).
    pub turn_slack: Option<f64>,
}

impl RunOptions {
    /// Reads the properties. Errors unless:
    ///
    /// 1. Each flag is unset, `true`, or `false`
    /// 2. The tour, the walk, the eyes' detail, and the GPU's aim are each
    ///    unset or a number over 0
    /// 3. The scale, the history's scale, and the history's most and least
    ///    parts are each unset or over 0 and at most 1
    /// 4. The detail, the least and most details, and the turn slack are
    ///    each unset or a number of 0 or more
    /// 5. The late frames and their window are each unset or a whole number
    ///    over 0
    pub fn read() -> Result<Self> {
        let text = |name| getprop(name).map(|value| (!value.is_empty()).then_some(value));

        let number = |name: &'static str, wants: &'static str, accepts: fn(f64) -> bool| {
            text(name)?
                .map(|value| {
                    value
                        .parse()
                        .ok()
                        .filter(|&number| accepts(number))
                        .ok_or(Error::NumberProperty { name, value, wants })
                })
                .transpose()
        };

        let positive = |name| number(name, "a number over 0", |n| n.is_finite() && n > 0.0);
        let part = |name| {
            number(name, "a scale over 0 and at most 1", |n| {
                n > 0.0 && n <= 1.0
            })
        };
        let detail = |name| number(name, "a detail of 0 or more", |n| n.is_finite() && n >= 0.0);
        let degrees = |name| number(name, "degrees of 0 or more", |n| n.is_finite() && n >= 0.0);

        let frames = |name: &'static str| {
            text(name)?
                .map(|value| {
                    value
                        .parse()
                        .ok()
                        .filter(|&frames: &usize| frames > 0)
                        .ok_or(Error::NumberProperty {
                            name,
                            value,
                            wants: "a whole number over 0",
                        })
                })
                .transpose()
        };

        Ok(RunOptions {
            view: text(VIEW)?.unwrap_or_else(|| DEFAULT_VIEW.to_owned()),
            statistics: flag(STATISTICS)?.unwrap_or(false),
            models: flag(MODELS)?.unwrap_or(true),
            tests: flag(TESTS)?.unwrap_or(false),
            model: text(MODEL)?,
            tour: positive(TOUR)?,
            walk: positive(WALK)?,
            scale: part(SCALE)?.unwrap_or(1.0),
            insets: flag(INSETS)?,
            eyes_detail: positive(EYES_DETAIL)?.unwrap_or(1.0),
            detail: detail(DETAIL)?,
            history: flag(HISTORY)?,
            history_scale: part(HISTORY_SCALE)?,
            history_most: part(HISTORY_MOST)?,
            history_least: part(HISTORY_LEAST)?,
            detail_least: detail(DETAIL_LEAST)?,
            detail_most: detail(DETAIL_MOST)?,
            gpu_aim: positive(GPU_AIM)?,
            late_frames: frames(LATE_FRAMES)?,
            late_window: frames(LATE_WINDOW)?,
            turn_slack: degrees(TURN_SLACK)?,
        })
    }
}

/// The flag the system property `name` holds, or none when the property
/// is unset.
fn flag(name: &'static str) -> Result<Option<bool>> {
    match getprop(name)?.as_str() {
        "" => Ok(None),
        "true" => Ok(Some(true)),
        "false" => Ok(Some(false)),
        value => Err(Error::FlagProperty {
            name,
            value: value.to_owned(),
        }),
    }
}
