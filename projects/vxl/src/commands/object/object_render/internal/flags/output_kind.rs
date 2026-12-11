use crate::CliValue;

/// Where the rendered views go.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum OutputKind {
    /// Inline in the terminal.
    Terminal,

    /// A PNG per view beside the input.
    Png,
}

impl CliValue for OutputKind {
    const VARIANTS: &'static [(Self, &'static str, &'static str)] = &[
        (OutputKind::Terminal, "terminal", "Inline in the terminal"),
        (OutputKind::Png, "png", "A PNG per view beside the input"),
    ];
}
