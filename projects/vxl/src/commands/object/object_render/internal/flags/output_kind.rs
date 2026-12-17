use crate::CliValue;

/// Where the rendered images go.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OutputKind {
    /// Inline in the terminal.
    Terminal,

    /// A PNG per image beside the input.
    Png,

    /// An MP4 per image beside the input, which a play pose fills.
    Mp4,
}

impl CliValue for OutputKind {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (OutputKind::Terminal, "terminal", "Inline in the terminal"),
        (OutputKind::Png, "png", "A PNG per image beside the input"),
        (
            OutputKind::Mp4,
            "mp4",
            "An MP4 per image beside the input, which a play pose fills",
        ),
    ];
}
