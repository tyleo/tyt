use branded_id::U32Id;
use sdfcore::SdfStep;

/// A `carve` step named `name` of the shape at `shape`.
pub fn carve(name: &str, shape: u32) -> SdfStep {
    SdfStep::Carve {
        name: name.to_string(),
        shape_id: U32Id::from_u32(shape),
    }
}
