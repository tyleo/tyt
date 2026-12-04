use std::{
    collections::HashSet,
    f64::consts::{FRAC_PI_2, FRAC_PI_3},
};
use ty_math::{TyBoundsF64, TyQuaternionF64, TyVector3F64};
use voxrender_bench::{GalleryControls, HeadsetEye, HeadsetStand, look_step};
use winit::keyboard::KeyCode;

/// The radians a window's image spans from its top to its bottom.
const SPAN: f64 = FRAC_PI_3;

/// The radians the head turns as the pointer drags across the window's
/// height.
const TURN: f64 = 2.0;

/// The most radians the head tips up or down.
const TIP: f64 = FRAC_PI_2 * 89.0 / 90.0;

/// The lines of the wheel that double the head's speed.
const LINES: f64 = 4.0;

/// The least and the most times the gallery's full speed the head moves
/// at.
const SPEEDS: [f64; 2] = [1.0 / 4096.0, 16.0];

/// A keyboard and a mouse as a gallery's controls and as the head its view
/// looks from:
///
/// 1. W and S move ahead and back the way the head looks. A and D walk to
///    each side. The arrows move as those four keys do. E rises, and Q
///    sinks
/// 2. A drag turns the head, and the wheel sets how fast the head moves
/// 3. N steps to the next model, and P to the one before
/// 4. Tab switches the model between the table and life size
/// 5. R sets the model, the head, and the speed back as the model landed
pub struct GalleryKeys {
    /// The keys held down.
    down: HashSet<KeyCode>,

    /// The models the presses since the last read step by.
    step: i32,

    /// Whether a press since the last read switches the model's size.
    resize: bool,

    /// Whether a press since the last read sets the model back as it
    /// landed.
    reset: bool,

    /// The radians the head has turned to its left.
    turn: f64,

    /// The radians the head has tipped up.
    tip: f64,

    /// The times the gallery's full speed the head moves at.
    speed: f64,
}

impl GalleryKeys {
    /// Keys with none held, under a head that faces the center of a model
    /// on its table.
    pub fn new() -> Self {
        let bounds = TyBoundsF64::new(TyVector3F64::ZERO, TyVector3F64::ONE);
        let stand = HeadsetStand::table(&bounds);
        let center = (bounds.center - stand.origin) / stand.scale;

        GalleryKeys {
            down: HashSet::new(),
            step: 0,
            resize: false,
            reset: false,
            turn: 0.0,
            tip: center.y.atan2(-center.z),
            speed: 1.0,
        }
    }

    /// Turns the head back to where it started.
    pub fn restart(&mut self) {
        let start = Self::new();

        self.turn = start.turn;
        self.tip = start.tip;
    }

    /// Takes the key `code` going down or coming up. `repeat` marks a press
    /// the keyboard sends while the key stays down.
    pub fn key(&mut self, code: KeyCode, down: bool, repeat: bool) {
        if !down {
            self.down.remove(&code);

            return;
        }

        self.down.insert(code);

        if repeat {
            return;
        }

        match code {
            KeyCode::KeyN => self.step += 1,

            KeyCode::KeyP => self.step -= 1,

            KeyCode::Tab => self.resize = true,

            KeyCode::KeyR => {
                self.reset = true;
                self.speed = 1.0;
                self.restart();
            }

            _ => {}
        }
    }

    /// Lets go of every key.
    pub fn release(&mut self) {
        self.down.clear();
    }

    /// Turns the head for a pointer drag `across` to the right and `down`,
    /// each as a part of the window's height.
    pub fn drag(&mut self, across: f64, down: f64) {
        self.turn -= across * TURN;
        self.tip = (self.tip - down * TURN).clamp(-TIP, TIP);
    }

    /// Speeds the head up for positive `lines` of the wheel and slows it
    /// for negative ones. The speed stays within `SPEEDS`.
    pub fn wheel(&mut self, lines: f64) {
        self.speed = (self.speed * (lines / LINES).exp2()).clamp(SPEEDS[0], SPEEDS[1]);
    }

    /// What the keys ask of the next frame. The steps, the switch, and the
    /// reset then start over.
    pub fn read(&mut self) -> GalleryControls {
        let any = |codes: &[KeyCode]| codes.iter().any(|code| self.down.contains(code));
        let axis = |up: &[KeyCode], down: &[KeyCode]| {
            f64::from(u8::from(any(up))) - f64::from(u8::from(any(down)))
        };

        // W, A, S, D, and the arrows move the way the head looks. E and Q
        // stay upright.
        let looked = look_step(
            self.rotation().to_array().map(|value| value as f32),
            axis(
                &[KeyCode::KeyD, KeyCode::ArrowRight],
                &[KeyCode::KeyA, KeyCode::ArrowLeft],
            ) as f32,
            axis(
                &[KeyCode::KeyW, KeyCode::ArrowUp],
                &[KeyCode::KeyS, KeyCode::ArrowDown],
            ) as f32,
        );
        let upright = TyVector3F64::Y * axis(&[KeyCode::KeyE], &[KeyCode::KeyQ]);
        let step = (TyVector3F64::from_array(looked.map(f64::from)) + upright) * self.speed;

        let controls = GalleryControls {
            step: self.step,
            resize: self.resize,
            reset: self.reset,
            walk: [step.x as f32, -step.z as f32],
            rise: step.y as f32,
            ..GalleryControls::default()
        };

        self.step = 0;
        self.resize = false;
        self.reset = false;

        controls
    }

    /// The head as both of a headset's eyes, for a window `aspect` times as
    /// wide as it is tall. The head sits at the tracking space's origin.
    pub fn eyes(&self, aspect: f64) -> [HeadsetEye; 2] {
        let up = (SPAN / 2.0).tan();
        let right = up * aspect;

        [HeadsetEye {
            position: [0.0; 3],
            rotation: self.rotation().to_array().map(|value| value as f32),
            tangents: [-right, right, up, -up].map(|value| value as f32),
        }; 2]
    }

    /// The head's rotation in the tracking space.
    fn rotation(&self) -> TyQuaternionF64 {
        TyQuaternionF64::from_rotation_y(self.turn) * TyQuaternionF64::from_rotation_x(self.tip)
    }
}

#[cfg(test)]
mod tests {
    use crate::GalleryKeys;
    use ty_math::{TyQuaternionF64, TyVector3F64};
    use winit::keyboard::KeyCode;

    /// The way the head of `keys` faces.
    fn ahead(keys: &GalleryKeys) -> TyVector3F64 {
        let [eye, _] = keys.eyes(1.0);

        TyQuaternionF64::from_array(eye.rotation.map(f64::from)) * -TyVector3F64::Z
    }

    /// The way a read of `keys` moves the head in the tracking space.
    fn moved(keys: &mut GalleryKeys) -> TyVector3F64 {
        let controls = keys.read();
        let [across, along] = controls.walk.map(f64::from);

        TyVector3F64::new(across, f64::from(controls.rise), -along)
    }

    #[test]
    fn the_keys_move_the_way_the_head_looks() {
        let mut keys = GalleryKeys::new();

        // The head turns to its right and looks up.
        keys.drag(0.3, -0.4);
        assert!(ahead(&keys).x > 0.2 && ahead(&keys).y > 0.5);

        keys.key(KeyCode::KeyW, true, false);
        assert!((moved(&mut keys) - ahead(&keys)).length() < 1e-6);

        keys.key(KeyCode::KeyW, false, false);
        keys.key(KeyCode::KeyS, true, false);
        assert!((moved(&mut keys) + ahead(&keys)).length() < 1e-6);

        // D walks level, square to the way the head looks.
        keys.key(KeyCode::KeyS, false, false);
        keys.key(KeyCode::KeyD, true, false);

        let right = moved(&mut keys);
        assert!(right.y.abs() < 1e-6 && right.dot(ahead(&keys)).abs() < 1e-6);
        assert!(right.x > 0.0 && (right.length() - 1.0).abs() < 1e-6);

        // E rises straight up, whatever way the head looks.
        keys.key(KeyCode::KeyD, false, false);
        keys.key(KeyCode::KeyE, true, false);
        assert!((moved(&mut keys) - TyVector3F64::Y).length() < 1e-6);
    }

    #[test]
    fn r_sets_the_head_and_the_speed_back() {
        let mut keys = GalleryKeys::new();
        let start = ahead(&keys);

        keys.drag(0.3, -0.4);
        keys.wheel(8.0);
        keys.key(KeyCode::KeyR, true, false);
        keys.key(KeyCode::KeyE, true, false);

        let first = keys.read();

        assert!(first.reset);
        assert_eq!(first.rise, 1.0);
        assert!((ahead(&keys) - start).length() < 1e-12);

        // A held R resets once.
        keys.key(KeyCode::KeyR, true, true);
        assert!(!keys.read().reset);
    }

    #[test]
    fn the_wheel_sets_how_fast_the_head_moves() {
        let mut keys = GalleryKeys {
            tip: 0.0,
            ..GalleryKeys::new()
        };

        keys.key(KeyCode::KeyW, true, false);
        keys.key(KeyCode::KeyE, true, false);

        // Four lines double the speed, and four back halve it.
        keys.wheel(4.0);
        assert_eq!(moved(&mut keys), TyVector3F64::new(0.0, 2.0, -2.0));

        keys.wheel(-8.0);
        assert_eq!(moved(&mut keys), TyVector3F64::new(0.0, 0.5, -0.5));

        // The speed stops at its most and at its least.
        keys.wheel(1e3);
        assert_eq!(moved(&mut keys).y, 16.0);

        keys.wheel(-1e3);
        assert_eq!(moved(&mut keys).y, 1.0 / 4096.0);
    }

    #[test]
    fn a_press_steps_once_and_a_held_key_walks() {
        // A level head walks along the floor.
        let mut keys = GalleryKeys {
            tip: 0.0,
            ..GalleryKeys::new()
        };

        keys.key(KeyCode::KeyN, true, false);
        keys.key(KeyCode::KeyN, true, true);
        keys.key(KeyCode::Tab, true, false);
        keys.key(KeyCode::KeyW, true, false);
        keys.key(KeyCode::KeyA, true, false);

        let first = keys.read();

        assert_eq!(first.step, 1);
        assert!(first.resize);
        assert_eq!(first.walk, [-1.0, 1.0]);

        keys.key(KeyCode::KeyA, false, false);

        let second = keys.read();

        assert_eq!(second.step, 0);
        assert!(!second.resize);
        assert_eq!(second.walk, [0.0, 1.0]);

        keys.release();

        assert_eq!(keys.read().walk, [0.0, 0.0]);

        // An arrow walks to its side as A and D do.
        keys.key(KeyCode::ArrowRight, true, false);

        let third = keys.read();

        assert_eq!(third.walk, [1.0, 0.0]);
        assert_eq!(third.step, 0);
    }

    #[test]
    fn a_drag_turns_the_head_the_way_the_pointer_moves() {
        let mut keys = GalleryKeys::new();

        // The head starts level across and tipped down to the table.
        let start = ahead(&keys);

        assert!(start.x.abs() < 1e-6 && start.y < 0.0 && start.z < 0.0);

        keys.drag(0.25, 0.0);
        assert!(ahead(&keys).x > 0.0);

        keys.drag(0.0, -0.5);
        assert!(ahead(&keys).y > 0.0);

        // The head tips no further than straight up.
        keys.drag(0.0, -10.0);
        assert!(ahead(&keys).y < 1.0);

        keys.restart();
        assert!((ahead(&keys) - start).length() < 1e-12);
    }

    #[test]
    fn the_eyes_take_the_windows_shape() {
        let [eye, _] = GalleryKeys::new().eyes(2.0);
        let [left, right, up, down] = eye.tangents;

        assert_eq!([left, down], [-right, -up]);
        assert!((right / up - 2.0).abs() < 1e-6);
    }
}
