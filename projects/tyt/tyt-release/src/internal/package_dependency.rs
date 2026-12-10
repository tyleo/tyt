use serde::Deserialize;

/// One dependency of a [`Package`](crate::Package).
#[derive(Clone, Debug, Deserialize)]
pub struct PackageDependency {
    /// The dependency's crate name.
    pub name: String,

    /// `dev` or `build`, or `None` for a normal dependency.
    pub kind: Option<String>,
}

impl PackageDependency {
    /// Whether this is a dev-dependency.
    pub fn is_dev(&self) -> bool {
        self.kind.as_deref() == Some("dev")
    }
}
