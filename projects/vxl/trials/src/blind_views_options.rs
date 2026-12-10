/// What [`blind_views`](crate::blind_views()) renders.
#[derive(Clone, Debug, PartialEq)]
pub struct BlindViewsOptions {
    /// The prompt's directory.
    pub directory: String,

    /// One source per label A, B, and so on, comma-separated: 1 and 2 for the
    /// round's runs, r1 and r2 for the reference round's.
    pub order: String,

    /// The archived round to judge in place of the live one.
    pub round: Option<String>,

    /// The archived round whose runs `r1` and `r2` name.
    pub reference: Option<String>,
}
