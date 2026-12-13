use ty_math::{TyQuaternionF64, TyTransformF64, TyVector3F64};

/// One field of a node's transform, with its value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VoxTransformField {
    /// A position.
    Position(TyVector3F64),

    /// A rotation.
    Rotation(TyQuaternionF64),

    /// A per-axis scale.
    Scale(TyVector3F64),
}

impl VoxTransformField {
    /// Writes the field's value into `transform`, leaving its other fields.
    pub fn set_in(&self, transform: &mut TyTransformF64) {
        match *self {
            VoxTransformField::Position(position) => transform.position = position,
            VoxTransformField::Rotation(rotation) => transform.rotation = rotation,
            VoxTransformField::Scale(scale) => transform.scale = scale,
        }
    }
}
