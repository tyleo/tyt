/// The values a line's profiles give one of a subcommand's options.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileDefault {
    /// The option's id.
    pub id: String,

    /// The values, as a line writes them.
    pub values: Vec<String>,
}
