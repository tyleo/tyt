use crate::{Dimension, Domain, Scalar};
use std::fmt::{Display, Formatter, Result as FmtResult};

/// A value's type.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Type {
    /// What the value has one entry per.
    pub domain: Domain,

    /// The vec width.
    pub dimension: Dimension,

    /// The component type.
    pub scalar: Scalar,
}

impl Type {
    /// The type of the given domain, dimension, and scalar.
    pub fn new(domain: Domain, dimension: Dimension, scalar: Scalar) -> Type {
        Type {
            domain,
            dimension,
            scalar,
        }
    }

    /// The same type over another domain.
    pub fn with_domain(self, domain: Domain) -> Type {
        Type { domain, ..self }
    }
}

impl Display for Type {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        write!(
            formatter,
            "{} {} {}",
            self.domain, self.dimension, self.scalar
        )
    }
}
