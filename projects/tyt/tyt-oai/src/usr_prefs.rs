use crate::ImgPrefs;

/// Preferences for `tyt oai`, loaded from the `oai` section of `.tytconfig` and
/// `.tytusrconfig`.
#[derive(Debug, Default)]
#[cfg_attr(
    feature = "impl",
    derive(serde::Deserialize),
    serde(deny_unknown_fields)
)]
pub struct UsrPrefs {
    /// The OpenAI API key.
    #[cfg_attr(feature = "impl", serde(rename = "apiKey"))]
    pub api_key: Option<String>,

    /// Preferences for `tyt oai img`, read from `oai.img`.
    #[cfg_attr(feature = "impl", serde(default))]
    pub img: ImgPrefs,
}
