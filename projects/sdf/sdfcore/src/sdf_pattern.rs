use crate::{BSdfMaterial, SdfBorder};
use branded_id::U32Id;
use std::num::NonZeroU32;
use ty_math::TyAxis3;

/// A pattern picking one material per cell: an entry of
/// [`SdfState::patterns`](crate::SdfState::patterns).
#[derive(Clone, Debug, PartialEq)]
pub enum SdfPattern {
    /// Slabs across an axis that cycle through the materials.
    Bands {
        material_ids: Vec<U32Id<BSdfMaterial>>,

        axis: TyAxis3,

        period: f64,

        warp: f64,

        seed: i32,
    },

    /// Courses of bricks that each take a random pick, with a border between
    /// them.
    Bricks {
        material_ids: Vec<U32Id<BSdfMaterial>>,

        length: f64,

        height: f64,

        axis: TyAxis3,

        seed: i32,

        border: SdfBorder,
    },

    /// Irregular cells that each take a random pick, with a border between
    /// them.
    Cells {
        material_ids: Vec<U32Id<BSdfMaterial>>,

        size: f64,

        seed: i32,

        border: SdfBorder,
    },

    /// Cubes that alternate the materials.
    Checker {
        material_ids: Vec<U32Id<BSdfMaterial>>,

        size: f64,
    },

    /// Equal spans along an axis that take the materials in order.
    Gradient {
        material_ids: Vec<U32Id<BSdfMaterial>>,

        axis: TyAxis3,

        from: f64,

        to: f64,

        warp: f64,

        seed: i32,
    },

    /// Rings around an axis that each take a random pick.
    Grain {
        material_ids: Vec<U32Id<BSdfMaterial>>,

        axis: TyAxis3,

        period: f64,

        warp: f64,

        seed: i32,
    },

    /// Fractal noise split into value ranges that take the materials in order.
    Noise {
        material_ids: Vec<U32Id<BSdfMaterial>>,

        scale: f64,

        octaves: NonZeroU32,

        seed: i32,
    },

    /// A base material with random accents.
    Speckle {
        base_id: U32Id<BSdfMaterial>,

        accent_ids: Vec<U32Id<BSdfMaterial>>,

        size: f64,

        density: f64,

        seed: i32,
    },
}
