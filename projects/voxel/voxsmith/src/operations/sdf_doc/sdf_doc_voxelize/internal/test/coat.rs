use branded_id::U32Id;
use sdfcore::{SdfSide, SdfStep, SdfStepMaterial, SdfStepOnto, SdfStepWithin};

/// A `coat` step named `name` of the material at `material`, `depth` deep
/// toward `sides`, at any slope, anywhere, and onto every cell.
pub fn coat(name: &str, material: u32, sides: Vec<SdfSide>, depth: f64) -> SdfStep {
    SdfStep::Coat {
        name: name.to_string(),
        material: SdfStepMaterial::Material(U32Id::from_u32(material)),
        sides,
        depth,
        slope: 90.0,
        within: SdfStepWithin::Anywhere,
        onto: SdfStepOnto::All,
    }
}
