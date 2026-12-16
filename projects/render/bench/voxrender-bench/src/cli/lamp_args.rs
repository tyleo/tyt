use crate::{Error, Result};
use clap::{ArgAction, Args};
use std::{collections::BTreeMap, result::Result as StdResult};
use voxrender_wgpu::LampShading;

/// How a view shades the scene's point and spot lights.
#[derive(Args, Clone, Debug)]
pub struct LampArgs {
    /// How the point and spot lights shade: `per-pixel` as the reference
    /// does, or `baked`, which bakes their diffuse light at each face
    /// corner as the view builds. Baked lights cost a pixel the same at any
    /// count and show no highlights.
    #[arg(
        value_name = "shading",
        long,
        default_value = "per-pixel",
        value_parser = shading
    )]
    pub lamp_shading: LampShading,

    /// The shading of one point or spot light over `--lamp-shading`: its
    /// index among the scene's lights, then `=` and its shading, such as
    /// `3=baked`.
    #[arg(
        value_name = "light=shading",
        long,
        action = ArgAction::Append,
        value_parser = light_shading
    )]
    pub light_shading: Vec<(usize, LampShading)>,
}

impl LampArgs {
    /// Each light's shading from `--light-shading`. Errors if a light takes
    /// two.
    pub fn shadings(&self) -> Result<BTreeMap<usize, LampShading>> {
        let mut shadings = BTreeMap::new();

        for &(light, shading) in &self.light_shading {
            if shadings.insert(light, shading).is_some() {
                return Err(Error::ShadedTwice { light });
            }
        }

        Ok(shadings)
    }
}

fn shading(text: &str) -> StdResult<LampShading, String> {
    match text {
        "baked" => Ok(LampShading::Baked),
        "per-pixel" => Ok(LampShading::PerPixel),
        _ => Err(format!("{text:?} is not `baked` or `per-pixel`")),
    }
}

fn light_shading(text: &str) -> StdResult<(usize, LampShading), String> {
    let (light, shaded) = (text.split_once('='))
        .ok_or_else(|| format!("{text:?} is not a light's index, `=`, and a shading"))?;

    let light = (light.parse()).map_err(|_| format!("{light:?} is not a light's index"))?;

    Ok((light, shading(shaded)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[derive(Parser)]
    struct Line {
        #[command(flatten)]
        lamps: LampArgs,
    }

    #[test]
    fn a_light_takes_its_shading_over_the_lamps() {
        let line = Line::parse_from([
            "line",
            "--lamp-shading",
            "baked",
            "--light-shading",
            "3=per-pixel",
        ]);

        assert_eq!(line.lamps.lamp_shading, LampShading::Baked);
        assert_eq!(
            line.lamps.shadings().unwrap(),
            BTreeMap::from([(3, LampShading::PerPixel)])
        );
        assert_eq!(
            Line::parse_from(["line"]).lamps.lamp_shading,
            LampShading::PerPixel
        );
    }

    #[test]
    fn a_light_shaded_twice_errors() {
        let line = Line::parse_from([
            "line",
            "--light-shading",
            "1=baked",
            "--light-shading",
            "1=baked",
        ]);

        assert!(matches!(
            line.lamps.shadings(),
            Err(Error::ShadedTwice { light: 1 })
        ));
        assert!(Line::try_parse_from(["line", "--light-shading", "1"]).is_err());
        assert!(Line::try_parse_from(["line", "--lamp-shading", "smooth"]).is_err());
    }
}
