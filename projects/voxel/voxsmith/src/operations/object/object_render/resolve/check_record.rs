use crate::{
    Error, Result,
    operations::object::{LightRecord, RenderElement, RenderRecord, SkyRecord, SkySpritePlacement},
};
use voxrender::RenderBloom;

/// Errors unless `record` has an image with two positive sides, a bloom in
/// range, at least one view, and a sky that [`check_sky`] passes.
pub fn check_record(record: &RenderRecord) -> Result<()> {
    if record.width == 0 || record.height == 0 {
        return Err(Error::render_record(
            RenderElement::Image,
            format!(
                "is {} by {}, and each side must be greater than 0",
                record.width, record.height
            ),
        ));
    }

    check_bloom(&record.bloom)?;

    if record.views.is_empty() {
        return Err(Error::render_record(
            RenderElement::Views,
            "holds no view, and a run needs at least one",
        ));
    }

    if let Some(sky) = &record.sky {
        check_sky(sky, record)?;
    }

    Ok(())
}
/// Errors if `record` holds a background beside `sky`, or a sprite of `sky`
/// is not below 180 degrees wide or follows a light that is not one of
/// `record`'s directional lights.
fn check_sky(sky: &SkyRecord, record: &RenderRecord) -> Result<()> {
    if record.background.is_some() {
        return Err(Error::render_record(
            RenderElement::Sky,
            "comes with a background, and a sky covers every pixel a background would",
        ));
    }

    for (index, sprite) in sky.sprites.iter().enumerate() {
        let element = || RenderElement::SkySprite { index };

        if !(sprite.width > 0.0 && sprite.width < 180.0) {
            return Err(Error::render_record(
                element(),
                format!(
                    "is {} degrees wide, and a sprite's width must be greater than 0 and below \
                     180",
                    sprite.width
                ),
            ));
        }

        if let SkySpritePlacement::Light { light_id } = sprite.placement {
            match record.lights.get(light_id.to_usize_id()) {
                Some(LightRecord::Directional { .. }) => {}

                Some(_) => {
                    return Err(Error::render_record(
                        element(),
                        format!("follows light {light_id}, which is not directional"),
                    ));
                }

                None => {
                    return Err(Error::render_record(
                        element(),
                        format!(
                            "follows light {light_id}, and the run holds {} lights",
                            record.lights.len()
                        ),
                    ));
                }
            }
        }
    }

    Ok(())
}
/// Errors unless `bloom` has a finite strength and threshold of zero or
/// more and a finite positive radius.
fn check_bloom(bloom: &RenderBloom) -> Result<()> {
    // Errors unless `value` is finite and above 0, or at 0 where `zero_fits`.
    let check = |name: &str, value: f64, zero_fits: bool| {
        let (fits, bound) = if zero_fits {
            (value >= 0.0, "0 or more")
        } else {
            (value > 0.0, "greater than 0")
        };

        if value.is_finite() && fits {
            Ok(())
        } else {
            Err(Error::render_record(
                RenderElement::Bloom,
                format!("has a {name} of {value}, and it must be finite and {bound}"),
            ))
        }
    };

    check("strength", bloom.strength, true)?;
    check("radius", bloom.radius, false)?;
    check("threshold", bloom.threshold, true)
}
