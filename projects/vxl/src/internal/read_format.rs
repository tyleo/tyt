use crate::CliValue;
use voxconv::ReadFormat;

impl CliValue for ReadFormat {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (ReadFormat::Goxl, "goxl", "Goxel, the `.gox` file"),
        (ReadFormat::MVox, "mvox", "MagicaVoxel, the `.vox` file"),
        (ReadFormat::Qb, "qb", "Qubicle Binary, the `.qb` file"),
        (
            ReadFormat::Qbt,
            "qbt",
            "Qubicle Binary Tree, the `.qbt` file",
        ),
        (
            ReadFormat::Qbcl,
            "qbcl",
            "Qubicle Construction Library, the `.qbcl` file",
        ),
        (
            ReadFormat::VMax,
            "vmax",
            "Voxel Max, the `.vmax` package directory",
        ),
        (
            ReadFormat::Voxj,
            "voxj",
            "Voxel Json, the `.voxj` and `.voxjz` documents",
        ),
    ];
}
