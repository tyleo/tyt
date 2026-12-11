use branded_id::U32Id;
use sdfcore::{SdfStep, SdfStepMaterial};

/// An `add` step named `name` of the shape at `shape` in the material at
/// `material`.
pub fn add(name: &str, shape: u32, material: u32) -> SdfStep {
    SdfStep::Add {
        name: name.to_string(),
        shape_id: U32Id::from_u32(shape),
        material: SdfStepMaterial::Material(U32Id::from_u32(material)),
    }
}
