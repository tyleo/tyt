use crate::{EyeField, ViewEye};
use ty_math::{TyQuaternionF64, TyVector3F64};

/// The fields of eyes at the origin, 90 degrees wide and tall, that look
/// down -Z turned `yaw` degrees about +Y. At -90 degrees they look down the
/// row of [`row_lists`](crate::row_lists) along +X.
pub fn row_fields(yaw: f64) -> [EyeField; 2] {
    let rotation = TyQuaternionF64::from_rotation_y(yaw.to_radians());
    let eye = ViewEye::new(TyVector3F64::ZERO, rotation, -1.0, 1.0, 1.0, -1.0);

    [EyeField::new(&eye); 2]
}
