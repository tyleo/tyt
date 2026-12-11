use crate::CliValue;
use voxsmith::operations::mesh_doc::SurfaceMode;

impl CliValue for SurfaceMode {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (
            SurfaceMode::CenterInside,
            "center-inside",
            "Fill a cell when its center lies inside the surface. Expects a closed mesh",
        ),
        (
            SurfaceMode::TriangleCover,
            "triangle-cover",
            "Fill a cell when any triangle passes through it. Handles an open mesh, but marks both \
             sides of a face that lands on a cell boundary",
        ),
    ];
}
