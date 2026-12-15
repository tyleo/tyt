use crate::{HeadsetEye, HeadsetStand};
use std::fmt::{Display, Formatter, Result as FmtResult};
use ty_math::{TyBoundsF64, TyQuaternionF64, TyVector3F64};
use voxrender_bench_config::BenchStand;

/// The degrees a table pin's head looks down at the model.
const TABLE_PITCH: f64 = 13.0;

/// The meters from a pinned head's middle to each eye.
const HALF_APART: f32 = 0.0315;

/// The frames a pin's walk takes out, and again back.
const WALK_FRAMES: u32 = 900;

/// The frames a second a pin's walk counts.
const WALK_RATE: f64 = 90.0;

/// A stand and a head that hold a gallery's view still, for timing a view
/// with no one in the headset.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StandPin {
    /// A stand at `origin` in the scene, turned `turn` degrees about +Y and
    /// spanning `scale` scene meters a meter. The head looks down by `pitch`
    /// degrees. A `speed` over 0 walks the stand along +X at that many scene
    /// meters a second and back. A `spin` turns the stand that many degrees
    /// a second about +Y through the head.
    At {
        origin: TyVector3F64,
        turn: f64,
        pitch: f64,
        scale: f64,
        speed: f64,
        spin: f64,
    },

    /// The model's table stand with the model `times` as large around its
    /// center. The head looks down at the model.
    Table { times: f64 },
}

impl StandPin {
    /// The pin that holds the view `eyes` see from `stand`, without the
    /// head's roll or the eyes' spread.
    pub fn holding(stand: &HeadsetStand, eyes: &[HeadsetEye; 2]) -> Self {
        let [x, y, z] =
            [0, 1, 2].map(|axis| f64::from(eyes[0].position[axis] + eyes[1].position[axis]) / 2.0);

        let rotation = TyQuaternionF64::from_array(eyes[0].rotation.map(f64::from));
        let forward = rotation * -TyVector3F64::Z;

        StandPin::At {
            origin: stand.to_scene(TyVector3F64::new(x, y, z)),
            turn: (stand.turn + (-forward.x).atan2(-forward.z)).to_degrees(),
            pitch: -forward.y.clamp(-1.0, 1.0).asin().to_degrees(),
            scale: stand.scale,
            speed: 0.0,
            spin: 0.0,
        }
    }

    /// The stand the pin holds `frames` frames after it was set, for a
    /// model within `bounds`.
    pub fn stand(&self, bounds: &TyBoundsF64, frames: u32) -> HeadsetStand {
        match *self {
            StandPin::At {
                origin,
                turn,
                scale,
                speed,
                spin,
                ..
            } => {
                let frame = frames % (2 * WALK_FRAMES);
                let out = WALK_FRAMES - frame.abs_diff(WALK_FRAMES);
                let spun = f64::from(frames) / WALK_RATE * spin;

                HeadsetStand {
                    origin: origin + TyVector3F64::X * (f64::from(out) / WALK_RATE * speed),
                    turn: (turn + spun).to_radians(),
                    scale,
                }
            }

            StandPin::Table { times } => {
                let table = HeadsetStand::table(bounds);

                HeadsetStand {
                    origin: bounds.center + (table.origin - bounds.center) / times,
                    scale: table.scale / times,
                    ..table
                }
            }
        }
    }

    /// The pinned head's eyes, at the tracking space's origin and looking
    /// down by the pin's pitch. Each keeps the frustum of the matching eye
    /// of `eyes`.
    pub fn eyes(&self, eyes: &[HeadsetEye; 2]) -> [HeadsetEye; 2] {
        let pitch = match *self {
            StandPin::At { pitch, .. } => pitch,
            StandPin::Table { .. } => TABLE_PITCH,
        };

        let half = -pitch.to_radians() / 2.0;

        [(-HALF_APART, 0), (HALF_APART, 1)].map(|(across, eye)| HeadsetEye {
            position: [across, 0.0, 0.0],
            rotation: [half.sin() as f32, 0.0, 0.0, half.cos() as f32],
            tangents: eyes[eye].tangents,
        })
    }
}

impl From<BenchStand> for StandPin {
    fn from(stand: BenchStand) -> Self {
        match stand {
            BenchStand::At {
                origin: [x, y, z],
                turn,
                pitch,
                scale,
                speed,
                spin,
            } => StandPin::At {
                origin: TyVector3F64::new(x, y, z),
                turn,
                pitch,
                scale,
                speed,
                spin,
            },

            BenchStand::Table { times } => StandPin::Table { times },
        }
    }
}

impl Display for StandPin {
    /// Writes the pin as [`BenchStand`] reads it, with positions to the
    /// millimeter and angles to a hundredth of a degree.
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match *self {
            StandPin::At {
                origin,
                turn,
                pitch,
                scale,
                speed,
                spin,
            } => {
                write!(
                    f,
                    "{:.3} {:.3} {:.3} {turn:.2} {pitch:.2} {scale:.6}",
                    origin.x, origin.y, origin.z
                )?;

                if speed > 0.0 || spin != 0.0 {
                    write!(f, " {speed}")?;
                }

                if spin != 0.0 {
                    write!(f, " {spin}")?;
                }

                Ok(())
            }

            StandPin::Table { times: 1.0 } => write!(f, "table"),
            StandPin::Table { times } => write!(f, "table {times}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds() -> TyBoundsF64 {
        TyBoundsF64::new(
            TyVector3F64::new(10.0, 5.0, -20.0),
            TyVector3F64::new(3.0, 4.0, 12.0),
        )
    }

    fn eye(tangent: f32) -> HeadsetEye {
        HeadsetEye {
            position: [0.0; 3],
            rotation: [0.0, 0.0, 0.0, 1.0],
            tangents: [tangent; 4],
        }
    }

    #[test]
    fn a_pin_reads_back_as_it_writes() {
        for text in [
            "1340.500 -2.250 0.000 45.00 12.50 0.250000 1.5",
            "1340.500 -2.250 0.000 45.00 12.50 0.250000 0 90",
            "table",
            "table 4",
        ] {
            let pin = StandPin::from(text.parse::<BenchStand>().unwrap());

            assert_eq!(pin.to_string(), text);
        }
    }

    #[test]
    fn a_walk_goes_out_and_back() {
        let pin = StandPin::At {
            origin: TyVector3F64::new(10.0, 0.0, 0.0),
            turn: 0.0,
            pitch: 0.0,
            scale: 1.0,
            speed: 9.0,
            spin: 0.0,
        };

        let x = |frames| pin.stand(&bounds(), frames).origin.x;

        assert_eq!(x(0), 10.0);
        assert_eq!(x(90), 19.0);
        assert_eq!(x(WALK_FRAMES), 100.0);
        assert_eq!(x(2 * WALK_FRAMES - 90), 19.0);
        assert_eq!(x(2 * WALK_FRAMES), 10.0);
    }

    #[test]
    fn a_spin_turns_the_stand_by_frames_drawn() {
        let pin = StandPin::At {
            origin: TyVector3F64::ZERO,
            turn: 10.0,
            pitch: 0.0,
            scale: 1.0,
            speed: 0.0,
            spin: 90.0,
        };

        let turn = |frames| pin.stand(&bounds(), frames).turn.to_degrees();

        assert!((turn(0) - 10.0).abs() < 1e-9);
        assert!((turn(45) - 55.0).abs() < 1e-9);
    }

    #[test]
    fn a_table_pin_once_is_the_table_stand() {
        let pin = StandPin::Table { times: 1.0 };

        assert_eq!(pin.stand(&bounds(), 0), HeadsetStand::table(&bounds()));
    }

    #[test]
    fn a_table_pin_grows_the_model_around_its_center() {
        let table = HeadsetStand::table(&bounds());
        let grown = StandPin::Table { times: 4.0 }.stand(&bounds(), 0);
        let center = grown.to_scene(TyVector3F64::new(0.0, -0.25, -1.1));

        assert!((grown.scale - table.scale / 4.0).abs() < 1e-12);
        assert!((center - bounds().center).length() < 1e-9);
    }

    #[test]
    fn the_eyes_look_down_by_the_pitch_and_keep_their_frustums() {
        let eyes = StandPin::Table { times: 1.0 }.eyes(&[eye(-1.0), eye(1.0)]);

        assert_eq!(eyes[0].position, [-HALF_APART, 0.0, 0.0]);
        assert_eq!(eyes[1].tangents, [1.0; 4]);

        let down = (-TABLE_PITCH / 2.0).to_radians();

        assert!((eyes[0].rotation[0] - down.sin() as f32).abs() < 1e-7);
        assert!((eyes[0].rotation[3] - down.cos() as f32).abs() < 1e-7);
    }

    #[test]
    fn a_pin_holds_the_view_it_was_taken_from() {
        let pin = StandPin::At {
            origin: TyVector3F64::new(5.0, 2.0, -3.0),
            turn: 30.0,
            pitch: 20.0,
            scale: 2.0,
            speed: 0.0,
            spin: 0.0,
        };

        let stand = pin.stand(&bounds(), 0);
        let eyes = pin.eyes(&[eye(-1.0), eye(1.0)]);

        let StandPin::At {
            origin,
            turn,
            pitch,
            scale,
            ..
        } = StandPin::holding(&stand, &eyes)
        else {
            panic!("a held view is a stand");
        };

        assert!((origin - TyVector3F64::new(5.0, 2.0, -3.0)).length() < 1e-9);
        assert!((turn - 30.0).abs() < 1e-4);
        assert!((pitch - 20.0).abs() < 1e-4);
        assert_eq!(scale, 2.0);
    }
}
