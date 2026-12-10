use crate::{BSdfShape3d, SdfSide, SdfStepMaterial, SdfStepOnto, SdfStepWithin};
use branded_id::U32Id;
use ty_math::TyVector3F64;

/// One step of a part's list: an entry of
/// [`SdfState::steps`](crate::SdfState::steps).
#[derive(Clone, Debug, PartialEq)]
pub enum SdfStep {
    /// Fills the shape's cells.
    Add {
        name: String,

        shape_id: U32Id<BSdfShape3d>,

        material: SdfStepMaterial,
    },

    /// Empties the shape's cells.
    Carve {
        name: String,

        shape_id: U32Id<BSdfShape3d>,
    },

    /// Recolors the live cells whose point `depth` meters toward a listed side
    /// lies outside the part's earlier shapes. The point's copies shifted
    /// `depth / tan(slope)` meters across the side lie outside too.
    Coat {
        name: String,

        material: SdfStepMaterial,

        sides: Vec<SdfSide>,

        depth: f64,

        slope: f64,

        within: SdfStepWithin,

        onto: SdfStepOnto,
    },

    /// Recolors the live cells inside the shape.
    Paint {
        name: String,

        shape_id: U32Id<BSdfShape3d>,

        material: SdfStepMaterial,

        onto: SdfStepOnto,
    },

    /// Fills a cube `size` wide around each point.
    Set {
        name: String,

        points: Vec<TyVector3F64>,

        size: f64,

        material: SdfStepMaterial,
    },
}

impl SdfStep {
    /// The step's name.
    pub fn name(&self) -> &str {
        match self {
            SdfStep::Add { name, .. }
            | SdfStep::Carve { name, .. }
            | SdfStep::Coat { name, .. }
            | SdfStep::Paint { name, .. }
            | SdfStep::Set { name, .. } => name,
        }
    }
}
