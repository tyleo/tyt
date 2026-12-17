use serde::Deserialize;
use std::{num::NonZeroU32, str::FromStr};

/// A play pose's frames per second, 1 or more.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(try_from = "u32")]
pub struct PlayFps(pub(crate) NonZeroU32);

impl TryFrom<u32> for PlayFps {
    type Error = String;

    fn try_from(fps: u32) -> Result<Self, Self::Error> {
        NonZeroU32::new(fps)
            .map(PlayFps)
            .ok_or_else(|| format!("a play pose takes 1 frame per second or more, not `{fps}`"))
    }
}

impl FromStr for PlayFps {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let fps = value
            .parse::<u32>()
            .map_err(|_| format!("a play pose takes 1 frame per second or more, not `{value}`"))?;

        PlayFps::try_from(fps)
    }
}
