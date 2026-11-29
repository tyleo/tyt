use crate::{Error, Result, XrSystem};
use openxr::{
    Action, ActionSet, ActiveActionSet, Binding, Path, Session, Vector2f, Vulkan as XrVulkan,
};
use voxrender_bench::{GalleryControls, HeadsetEye, look_step, stick_speed};

/// The interaction profile the bindings below belong to. The runtime maps
/// it onto the controllers a headset has.
const PROFILE: &str = "/interaction_profiles/oculus/touch_controller";

/// The meters ahead of the head to the point a growing model holds still
/// around.
const HELD: f32 = 1.0;

/// The times the wearer's speed grows in a second under a full trigger.
const HASTE: f64 = 4.0;

/// The least and the most times the gallery's full speed the wearer moves
/// at.
const SPEEDS: [f64; 2] = [1.0 / 64.0, 16.0];

/// The Touch controllers as a gallery's controls:
///
/// 1. A or X steps to the next model, and B or Y to the one before
/// 2. The right stick turns the wearer about the room's upright with a
///    lean to a side. A push ahead or back tips them up or down the way
///    the head faces
/// 3. The left stick moves the way the head looks. A push ahead follows
///    the line of sight. A lean to a side walks level
/// 4. The right trigger speeds the wearer up while held, and the left one
///    slows them
/// 5. The right grip grows the model, and the left one shrinks it
/// 6. A press of either stick switches the model between the table and
///    life size
/// 7. The left controller's menu button sets the model and the speed back
///    as the model landed
pub struct GalleryInput {
    set: ActionSet,

    next: Action<bool>,

    previous: Action<bool>,

    resize: Action<bool>,

    reset: Action<bool>,

    walk: Action<Vector2f>,

    steer: Action<Vector2f>,

    grow: Action<f32>,

    shrink: Action<f32>,

    hasten: Action<f32>,

    slow: Action<f32>,

    /// The times the gallery's full speed the wearer moves at.
    speed: f64,
}

impl GalleryInput {
    /// Creates the actions and attaches them to `session`. The session takes
    /// no other action set after.
    pub fn new(xr: &XrSystem, session: &Session<XrVulkan>) -> Result<Self> {
        let instance = &xr.instance;

        let set = instance
            .create_action_set("gallery", "Model gallery", 0)
            .map_err(Error::Xr)?;

        let next = set
            .create_action("next", "Next model", &[])
            .map_err(Error::Xr)?;
        let previous = set
            .create_action("previous", "Model before", &[])
            .map_err(Error::Xr)?;
        let resize = set
            .create_action("resize", "Table or life size", &[])
            .map_err(Error::Xr)?;
        let reset = set
            .create_action("reset", "Start the model over", &[])
            .map_err(Error::Xr)?;
        let walk = set.create_action("walk", "Walk", &[]).map_err(Error::Xr)?;
        let steer = set
            .create_action("steer", "Turn and tip", &[])
            .map_err(Error::Xr)?;
        let grow = set
            .create_action("grow", "Grow the model", &[])
            .map_err(Error::Xr)?;
        let shrink = set
            .create_action("shrink", "Shrink the model", &[])
            .map_err(Error::Xr)?;
        let hasten = set
            .create_action("hasten", "Speed up", &[])
            .map_err(Error::Xr)?;
        let slow = set
            .create_action("slow", "Slow down", &[])
            .map_err(Error::Xr)?;

        let path = |text: &str| instance.string_to_path(text).map_err(Error::Xr);

        instance
            .suggest_interaction_profile_bindings(
                path(PROFILE)?,
                &[
                    Binding::new(&next, path("/user/hand/right/input/a/click")?),
                    Binding::new(&next, path("/user/hand/left/input/x/click")?),
                    Binding::new(&previous, path("/user/hand/right/input/b/click")?),
                    Binding::new(&previous, path("/user/hand/left/input/y/click")?),
                    Binding::new(&resize, path("/user/hand/left/input/thumbstick/click")?),
                    Binding::new(&resize, path("/user/hand/right/input/thumbstick/click")?),
                    Binding::new(&reset, path("/user/hand/left/input/menu/click")?),
                    Binding::new(&walk, path("/user/hand/left/input/thumbstick")?),
                    Binding::new(&steer, path("/user/hand/right/input/thumbstick")?),
                    Binding::new(&grow, path("/user/hand/right/input/squeeze/value")?),
                    Binding::new(&shrink, path("/user/hand/left/input/squeeze/value")?),
                    Binding::new(&hasten, path("/user/hand/right/input/trigger/value")?),
                    Binding::new(&slow, path("/user/hand/left/input/trigger/value")?),
                ],
            )
            .map_err(Error::Xr)?;

        session.attach_action_sets(&[&set]).map_err(Error::Xr)?;

        Ok(GalleryInput {
            set,
            next,
            previous,
            resize,
            reset,
            walk,
            steer,
            grow,
            shrink,
            hasten,
            slow,
            speed: 1.0,
        })
    }

    /// Reads the controllers as they stand now, `seconds` after the last
    /// read, for a wearer who looks through `eyes`. A button counts on the
    /// frame its press starts. Every control rests while the session lacks
    /// focus.
    pub fn read(
        &mut self,
        session: &Session<XrVulkan>,
        eyes: &[HeadsetEye; 2],
        seconds: f64,
    ) -> Result<GalleryControls> {
        session
            .sync_actions(&[ActiveActionSet::new(&self.set)])
            .map_err(Error::Xr)?;

        let pressed = |action: &Action<bool>| {
            action
                .state(session, Path::NULL)
                .map(|state| state.changed_since_last_sync && state.current_state)
                .map_err(Error::Xr)
        };

        let stick = |action: &Action<Vector2f>| {
            action
                .state(session, Path::NULL)
                .map(|state| state.current_state)
                .map_err(Error::Xr)
        };

        let pulled = |action: &Action<f32>| {
            action
                .state(session, Path::NULL)
                .map(|state| state.current_state)
                .map_err(Error::Xr)
        };

        let walk = stick(&self.walk)?;
        let steer = stick(&self.steer)?;
        let reset = pressed(&self.reset)?;
        let from = if reset { 1.0 } else { self.speed };
        let haste = f64::from(pulled(&self.hasten)? - pulled(&self.slow)?);

        let speed = (from * HASTE.powf(haste * seconds)).clamp(SPEEDS[0], SPEEDS[1]);

        // Both eyes look the way the head does.
        let [across, up, back] =
            look_step(eyes[0].rotation, stick_speed(walk.x), stick_speed(walk.y))
                .map(|step| (f64::from(step) * speed) as f32);

        self.speed = speed;

        Ok(GalleryControls {
            step: i32::from(pressed(&self.next)?) - i32::from(pressed(&self.previous)?),
            resize: pressed(&self.resize)?,
            reset,
            walk: [across, -back],
            rise: up,
            turn: stick_speed(steer.x),
            tip: stick_speed(steer.y),
            grow: stick_speed(pulled(&self.grow)? - pulled(&self.shrink)?),
            held: HELD,
        })
    }
}
