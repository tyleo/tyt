use ty_math::{TyQuaternionF64, TyTransformF64, TyVector3F64};

/// One cube's loop and turn in a [`BenchMotion`](crate::fixtures::BenchMotion).
pub struct CubePath {
    /// The middle of the loop the cube's center runs.
    pub center: TyVector3F64,

    /// How far the center swings from the middle along each axis.
    pub swing: TyVector3F64,

    /// The radians a second of the swing along each axis.
    pub rates: [f64; 3],

    /// Where the swing along each axis starts, in radians.
    pub phases: [f64; 3],

    /// The axis the cube turns about, a unit vector.
    pub axis: TyVector3F64,

    /// The radians a second the cube turns.
    pub spin: f64,

    /// Half the cube's grid in meters along each axis.
    pub half: TyVector3F64,

    /// The meters a cell spans.
    pub scale: f64,
}

impl CubePath {
    /// The cube's center `seconds` into its motion.
    pub fn center_at(&self, seconds: f64) -> TyVector3F64 {
        let swing = TyVector3F64::from_array(
            [0, 1, 2].map(|axis| (self.rates[axis] * seconds + self.phases[axis]).sin()),
        );

        self.center + self.swing * swing
    }

    /// The cube's transform `seconds` into its motion.
    pub fn at(&self, seconds: f64) -> TyTransformF64 {
        let center = self.center_at(seconds);
        let rotation = TyQuaternionF64::from_axis_angle(self.axis, self.spin * seconds);
        let position = center - rotation * self.half;

        TyTransformF64::new(position, rotation, TyVector3F64::splat(self.scale))
    }
}
