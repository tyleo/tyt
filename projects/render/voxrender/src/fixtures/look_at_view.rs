use crate::{RenderProjection, RenderView};
use ty_math::{TyPoseF64, TyQuaternionExt, TyQuaternionF64, TyVector3F64};

/// A perspective view for a square image at `position`, facing `target`
/// with a vertical field of view of `fov` degrees.
pub fn look_at_view(position: TyVector3F64, target: TyVector3F64, fov: f64) -> RenderView {
    RenderView {
        pose: TyPoseF64::new(
            position,
            TyQuaternionF64::from_look_direction(target - position, TyVector3F64::Y).unwrap(),
        ),
        projection: RenderProjection::from_fov(fov.to_radians(), 1, 1)
            .expect("the fixture's field of view is within range"),
    }
}
