use crate::{Error, Result, operations::object::MeshElement};

/// Passes the finite `component` through, erroring where it rounds past the
/// `f32` range. A glTF float holds `f32` alone, and the glTF writer rounds
/// each one to the nearest.
pub fn check_f32_range(element: &MeshElement, component: f64) -> Result<f64> {
    if (component as f32).is_finite() {
        Ok(component)
    } else {
        Err(Error::mesh_record(
            element.clone(),
            format!("holds {component}, past the f32 range of a glTF float"),
        ))
    }
}
