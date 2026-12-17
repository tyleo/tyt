use serde::Deserialize;
use std::{num::NonZeroU32, str::FromStr};

/// A filmstrip's frame count, 2 or more.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(try_from = "u32")]
pub struct FilmstripFrames(pub(crate) NonZeroU32);

impl TryFrom<u32> for FilmstripFrames {
    type Error = String;

    fn try_from(frames: u32) -> Result<Self, Self::Error> {
        NonZeroU32::new(frames)
            .filter(|frames| frames.get() >= 2)
            .map(FilmstripFrames)
            .ok_or_else(|| format!("a filmstrip takes 2 frames or more, not `{frames}`"))
    }
}

impl FromStr for FilmstripFrames {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let frames = value
            .parse::<u32>()
            .map_err(|_| format!("a filmstrip takes 2 frames or more, not `{value}`"))?;

        FilmstripFrames::try_from(frames)
    }
}
