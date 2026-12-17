use ty_math::{TyTransformF64, TyVector3F64};

/// The rows of a TLAS instance's transform for a placement whose grid
/// cells reach the world by `transform`: rotation times scale, then
/// position.
pub fn tlas_rows(transform: &TyTransformF64) -> [f32; 12] {
    let columns =
        [TyVector3F64::X, TyVector3F64::Y, TyVector3F64::Z].map(|axis| transform.rotation * axis);
    let scale = transform.scale.to_array();
    let position = transform.position.to_array();
    let mut rows = [0.0; 12];

    for row in 0..3 {
        for column in 0..3 {
            rows[row * 4 + column] = (columns[column].to_array()[row] * scale[column]) as f32;
        }

        rows[row * 4 + 3] = position[row] as f32;
    }

    rows
}
