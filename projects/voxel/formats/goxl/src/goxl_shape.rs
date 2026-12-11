/// The procedural shape backing a shape [`GoxlLayer`](crate::GoxlLayer), from
/// the layer's `shape` key. Goxel fills such a layer from the shape rather than
/// from stored blocks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GoxlShape {
    /// `"sphere"`.
    Sphere,

    /// `"cube"`.
    Cube,

    /// `"cylinder"`.
    Cylinder,
}

impl GoxlShape {
    /// The shape for an on-disk name, or `None` for a name Goxel does not
    /// define.
    pub fn from_name(name: &str) -> Option<Self> {
        [Self::Sphere, Self::Cube, Self::Cylinder]
            .into_iter()
            .find(|shape| shape.name() == name)
    }

    /// The on-disk name Goxel stores in a layer's `shape` key.
    pub fn name(self) -> &'static str {
        match self {
            Self::Sphere => "sphere",
            Self::Cube => "cube",
            Self::Cylinder => "cylinder",
        }
    }
}
