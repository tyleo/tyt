use crate::CliValue;
use voxconv::vmax::VMaxColorFormat;

impl CliValue for VMaxColorFormat {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (
            VMaxColorFormat::Png,
            "png",
            "Store colors as a `256 x 1` `palette*.png` image and leave the \
             `palette*.settings.vmaxpsb` sidecar without a `colors` table",
        ),
        (
            VMaxColorFormat::Plist,
            "plist",
            "Store colors in the `palette*.settings.vmaxpsb` sidecar's `colors` table and write no \
             `palette*.png`. The `pal` reference still names the absent image",
        ),
        (
            VMaxColorFormat::All,
            "all",
            "Store colors in both the image and the sidecar",
        ),
    ];
}
