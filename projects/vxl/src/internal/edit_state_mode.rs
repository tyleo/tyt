use crate::CliValue;
use voxconv::voxj::EditStateMode;

impl CliValue for EditStateMode {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (
            EditStateMode::Auto,
            "auto",
            "Record it only when some object carries margin around its live voxels",
        ),
        (
            EditStateMode::Always,
            "true",
            "Always record it, even when every object is already tight",
        ),
        (
            EditStateMode::Never,
            "false",
            "Never record it; margin around an object's live voxels is lost on reload",
        ),
    ];
}
