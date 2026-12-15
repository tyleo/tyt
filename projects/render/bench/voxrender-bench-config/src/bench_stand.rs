use serde::{Deserialize, Serialize};
use std::{
    fmt::{Display, Formatter, Result as FmtResult},
    str::FromStr,
};

/// A stand a gallery's view moves to, as `--place` and a `.voxbenchconfig`
/// write it.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(try_from = "String", into = "String")]
pub enum BenchStand {
    /// A stand at `origin` in the scene, turned `turn` degrees about +Y and
    /// spanning `scale` scene meters a meter. The head looks down by `pitch`
    /// degrees. A `speed` over 0 walks the stand along +X at that many scene
    /// meters a second and back. A `spin` turns the stand that many degrees
    /// a second about +Y through the head.
    At {
        origin: [f64; 3],
        turn: f64,
        pitch: f64,
        scale: f64,
        speed: f64,
        spin: f64,
    },

    /// The model's table stand with the model `times` as large around its
    /// center.
    Table { times: f64 },
}

impl FromStr for BenchStand {
    type Err = String;

    /// Reads a stand from `text`, which holds one of:
    ///
    /// 1. `x y z turn pitch scale`, then an optional speed and then an
    ///    optional spin, for [`BenchStand::At`]
    /// 2. `table`, then an optional count of times, for
    ///    [`BenchStand::Table`]
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let words: Vec<_> = text.split_whitespace().collect();
        let refused = || format!("{:?} is not a stand", text.trim());

        let numbers = |words: &[&str]| {
            (words.iter())
                .map(|word| word.parse::<f64>().ok().filter(|number| number.is_finite()))
                .collect::<Option<Vec<_>>>()
                .ok_or_else(refused)
        };

        match words.as_slice() {
            ["table", times @ ..] => match numbers(times)?.as_slice() {
                [] => Ok(BenchStand::Table { times: 1.0 }),
                [times] if *times > 0.0 => Ok(BenchStand::Table { times: *times }),
                _ => Err(refused()),
            },

            values => match numbers(values)?.as_slice() {
                [x, y, z, turn, pitch, scale, moves @ ..]
                    if *scale > 0.0
                        && moves.len() <= 2
                        && moves.first().is_none_or(|&speed| speed >= 0.0) =>
                {
                    Ok(BenchStand::At {
                        origin: [*x, *y, *z],
                        turn: *turn,
                        pitch: *pitch,
                        scale: *scale,
                        speed: moves.first().copied().unwrap_or(0.0),
                        spin: moves.get(1).copied().unwrap_or(0.0),
                    })
                }

                _ => Err(refused()),
            },
        }
    }
}

impl TryFrom<String> for BenchStand {
    type Error = String;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl Display for BenchStand {
    /// Writes the stand as [`FromStr`] reads it, with a speed and a spin
    /// only as far as the last that moves the stand.
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match *self {
            BenchStand::At {
                origin: [x, y, z],
                turn,
                pitch,
                scale,
                speed,
                spin,
            } => {
                write!(f, "{x} {y} {z} {turn} {pitch} {scale}")?;

                if speed != 0.0 || spin != 0.0 {
                    write!(f, " {speed}")?;
                }

                if spin != 0.0 {
                    write!(f, " {spin}")?;
                }

                Ok(())
            }

            BenchStand::Table { times: 1.0 } => write!(f, "table"),

            BenchStand::Table { times } => write!(f, "table {times}"),
        }
    }
}

impl From<BenchStand> for String {
    fn from(stand: BenchStand) -> Self {
        stand.to_string()
    }
}

#[cfg(test)]
mod tests {
    use crate::BenchStand;

    #[test]
    fn a_stand_reads_with_and_without_a_speed_and_a_spin() {
        assert_eq!(
            "1340 355 1310 0 30 1\n".parse(),
            Ok(BenchStand::At {
                origin: [1340.0, 355.0, 1310.0],
                turn: 0.0,
                pitch: 30.0,
                scale: 1.0,
                speed: 0.0,
                spin: 0.0,
            })
        );

        let Ok(BenchStand::At { speed, .. }) = "0 0 0 90 10 2 1.4".parse() else {
            panic!("the text holds a stand");
        };

        assert_eq!(speed, 1.4);

        let Ok(BenchStand::At { speed, spin, .. }) = "0 0 0 90 10 2 0 -45".parse() else {
            panic!("the text holds a stand");
        };

        assert_eq!((speed, spin), (0.0, -45.0));
    }

    #[test]
    fn a_table_reads_with_and_without_its_times() {
        assert_eq!("table".parse(), Ok(BenchStand::Table { times: 1.0 }));
        assert_eq!(" table 4 ".parse(), Ok(BenchStand::Table { times: 4.0 }));
    }

    #[test]
    fn other_text_is_refused() {
        for text in [
            "",
            " \n",
            "1 2 3",
            "1 2 3 4 5 0",
            "1 2 3 4 5 1 -1",
            "1 2 3 4 5 1 1 1 1",
            "1 2 3 4 5 NaN",
            "table 0",
            "table 1 2",
            "chair",
        ] {
            assert!(
                text.parse::<BenchStand>().is_err(),
                "{text:?} reads as a stand"
            );
        }
    }
}
