use crate::{
    Error, Result,
    operations::object::{RenderElement, SkyRecord, SkySpritePlacement, resolve_rotation},
};
use branded_id::{IdVec, U32Id};
use ty_math::{TyAngleUnit, TyVector3F64};
use voxrender::{BRenderLight, RenderSky, RenderSkySprite, RenderSkySpritePlacement};

/// The scene's form of `sky`, whose sprites follow the run's lights by
/// their scene ids in `light_ids`. Errors if a sprite's look-at aims at the
/// origin, or if [`RenderSky::new`] refuses a face or a sprite.
pub fn resolve_sky(
    sky: &SkyRecord,
    light_ids: &IdVec<BRenderLight, U32Id<BRenderLight>>,
) -> Result<RenderSky> {
    let sprites = (sky.sprites.iter().enumerate())
        .map(|(index, sprite)| {
            let placement = match sprite.placement {
                SkySpritePlacement::Rotation { rotation } => RenderSkySpritePlacement::Rotation {
                    rotation: resolve_rotation(&rotation, TyVector3F64::ZERO).ok_or_else(|| {
                        Error::render_record(
                            RenderElement::SkySprite { index },
                            "looks at the origin, where a sprite's rotation is read from",
                        )
                    })?,
                },

                SkySpritePlacement::Light { light_id } => RenderSkySpritePlacement::Light {
                    light_id: light_ids[light_id.to_usize_id()],
                },
            };

            Ok(RenderSkySprite {
                side: sprite.side,
                pixels: sprite.pixels.clone(),
                width: TyAngleUnit::Degrees.to_radians(sprite.width),
                placement,
            })
        })
        .collect::<Result<Vec<_>>>()?;

    Ok(RenderSky::new(
        sky.face_width,
        sky.faces.clone(),
        sky.strength,
        sprites,
    )?)
}
