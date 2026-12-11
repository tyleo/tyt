/// A library enum the command line takes by name. Each variant has the name a
/// user types and the help line `--help` prints beside it;
/// [`cli_value_parser`](crate::cli_value_parser) turns the set into a clap
/// value parser.
pub trait CliValue: Copy + PartialEq + Send + Sync + 'static {
    /// Every variant with its name and help line, in the order `--help` lists
    /// them.
    const VARIANTS: &'static [(Self, &'static str, &'static str)];

    /// The name a user types for this variant.
    fn name(self) -> &'static str {
        Self::VARIANTS
            .iter()
            .find(|(variant, _, _)| *variant == self)
            .map(|(_, name, _)| *name)
            .expect("VARIANTS lists every variant")
    }

    /// Parses a name, listing the accepted names on failure.
    fn parse(text: &str) -> Result<Self, String> {
        Self::VARIANTS
            .iter()
            .find(|(_, name, _)| *name == text)
            .map(|(variant, _, _)| *variant)
            .ok_or_else(|| {
                let names: Vec<_> = Self::VARIANTS.iter().map(|(_, name, _)| *name).collect();

                format!("`{text}` is not one of {}", names.join(", "))
            })
    }
}
