use crate::CliValue;
use voxsmith::operations::vox_doc::ValidateLayout;

impl CliValue for ValidateLayout {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (
            ValidateLayout::JsonCompact,
            "json-compact",
            "Compact, single-line JSON",
        ),
        (
            ValidateLayout::JsonPretty,
            "json-pretty",
            "Pretty-printed, multi-line JSON",
        ),
        (
            ValidateLayout::MdTables,
            "md-tables",
            "A file-name heading over one line per check and a closing summary of whether every \
             check passed",
        ),
    ];
}
