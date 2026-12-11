/// A material's shading model, the `_type` key of a `MATL` chunk.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum MVoxMaterialType {
    /// `_diffuse`.
    Diffuse,

    /// `_metal`.
    Metal,

    /// `_glass`.
    Glass,

    /// `_emit`.
    Emit,

    /// A `_type` value this crate does not model, preserved verbatim.
    Other(String),
}

impl MVoxMaterialType {
    /// The variant for a `_type` token, keeping an unmodeled token as
    /// [`Other`](Self::Other).
    pub fn from_token(token: &str) -> Self {
        [Self::Diffuse, Self::Metal, Self::Glass, Self::Emit]
            .into_iter()
            .find(|material_type| material_type.token() == token)
            .unwrap_or_else(|| Self::Other(token.to_owned()))
    }

    /// The `_type` token: the documented one for a modeled variant, the stored
    /// string for [`Other`](Self::Other).
    pub fn token(&self) -> &str {
        match self {
            Self::Diffuse => "_diffuse",
            Self::Metal => "_metal",
            Self::Glass => "_glass",
            Self::Emit => "_emit",
            Self::Other(token) => token,
        }
    }
}
