use crate::CliValue;
use voxsmith::operations::mesh_doc::OutOfRangeProperty;

impl CliValue for OutOfRangeProperty {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (
            OutOfRangeProperty::Error,
            "error",
            "Reject the mesh, naming the property and its value",
        ),
        (
            OutOfRangeProperty::Clamp,
            "clamp",
            "Clamp the value onto the range and voxelize on",
        ),
    ];
}
