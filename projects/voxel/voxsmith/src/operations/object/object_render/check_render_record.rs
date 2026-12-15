use crate::{
    Error, Result,
    operations::object::{
        BackgroundRecord, LightRecord, RenderElement, RenderRecord, SkyBackgroundRecord, SkyRecord,
        SkySpritePlacement,
    },
};
use voxrender::RenderBloom;

/// Errors unless `record` has an image with two positive sides, a bloom in
/// range, at least one view, and a sky that [`check_sky`] passes.
pub fn check_render_record(record: &RenderRecord) -> Result<()> {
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

    if let BackgroundRecord::Sky(sky) = &record.background {
        check_sky(sky, record)?;
    }

    Ok(())
}

/// Errors if a sprite of `sky` is not below 180 degrees wide, follows a
/// light that is not one of `record`'s directional lights, or lies over a
/// color that is not opaque.
fn check_sky(sky: &SkyRecord, record: &RenderRecord) -> Result<()> {
    if let SkyBackgroundRecord::Color(color) = sky.background
        && color.alpha != u8::MAX
        && !sky.sprites.is_empty()
    {
        return Err(Error::render_record(
            RenderElement::SkySprite { index: 0 },
            format!(
                "lies over a color of alpha {}, and only an opaque sky holds sprites",
                color.alpha
            ),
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
