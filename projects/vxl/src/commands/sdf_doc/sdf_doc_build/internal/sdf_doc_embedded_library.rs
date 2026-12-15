use sdfj::SdfjFile;
use serde::Deserialize;
use ty_preferences::Description;

/// A library a `.vxlconfig` layer holds whole.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SdfDocEmbeddedLibrary {
    /// What the library holds.
    pub(crate) description: Option<Description>,

    /// The library's `.sdfj` document.
    pub(crate) document: SdfjFile,
}
