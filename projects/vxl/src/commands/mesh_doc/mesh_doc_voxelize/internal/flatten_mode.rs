use crate::CliValue;
use voxsmith::utilities::FlattenMode;

impl CliValue for FlattenMode {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (
            FlattenMode::None,
            "none",
            "Keep a node for each placement, nested as the hierarchy nests",
        ),
        (
            FlattenMode::Nodes,
            "nodes",
            "Write one node for each root, holding every object below the root on one grid",
        ),
        (
            FlattenMode::Objects,
            "objects",
            "Write one node for each root, holding one object of every voxel below the root",
        ),
    ];
}
