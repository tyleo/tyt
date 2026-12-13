use ty_math::TyVector3F64;

/// A face of a sky's cube, named for the world axis it faces. Seen from
/// inside the cube, a face's columns run along its [`right`](Self::right)
/// and its rows run down from its [`up`](Self::up).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum SkyFace {
    /// The face toward +X.
    PositiveX,

    /// The face toward -X.
    NegativeX,

    /// The face overhead, toward +Y.
    PositiveY,

    /// The face underfoot, toward -Y.
    NegativeY,

    /// The face toward +Z, behind a view at rest.
    PositiveZ,

    /// The face toward -Z, ahead of a view at rest.
    NegativeZ,
}

impl SkyFace {
    /// Every face in the order a sky stores them.
    pub const ALL: [SkyFace; 6] = [
        SkyFace::PositiveX,
        SkyFace::NegativeX,
        SkyFace::PositiveY,
        SkyFace::NegativeY,
        SkyFace::PositiveZ,
        SkyFace::NegativeZ,
    ];

    /// The face's place in [`ALL`](Self::ALL).
    pub fn index(self) -> usize {
        match self {
            SkyFace::PositiveX => 0,
            SkyFace::NegativeX => 1,
            SkyFace::PositiveY => 2,
            SkyFace::NegativeY => 3,
            SkyFace::PositiveZ => 4,
            SkyFace::NegativeZ => 5,
        }
    }

    /// The unit direction to the face's center.
    pub fn forward(self) -> TyVector3F64 {
        match self {
            SkyFace::PositiveX => TyVector3F64::X,
            SkyFace::NegativeX => -TyVector3F64::X,
            SkyFace::PositiveY => TyVector3F64::Y,
            SkyFace::NegativeY => -TyVector3F64::Y,
            SkyFace::PositiveZ => TyVector3F64::Z,
            SkyFace::NegativeZ => -TyVector3F64::Z,
        }
    }

    /// The unit direction the face's columns run toward.
    pub fn right(self) -> TyVector3F64 {
        match self {
            SkyFace::PositiveX => TyVector3F64::Z,
            SkyFace::NegativeX => -TyVector3F64::Z,
            SkyFace::PositiveY | SkyFace::NegativeY | SkyFace::NegativeZ => TyVector3F64::X,
            SkyFace::PositiveZ => -TyVector3F64::X,
        }
    }

    /// The unit direction toward the face's top row.
    pub fn up(self) -> TyVector3F64 {
        match self {
            SkyFace::PositiveY => TyVector3F64::Z,
            SkyFace::NegativeY => -TyVector3F64::Z,
            _ => TyVector3F64::Y,
        }
    }

    /// The face's square in the cross, as `(column, row)` from the top
    /// left.
    pub fn cross_square(self) -> (u32, u32) {
        match self {
            SkyFace::PositiveX => (2, 1),
            SkyFace::NegativeX => (0, 1),
            SkyFace::PositiveY => (1, 0),
            SkyFace::NegativeY => (1, 2),
            SkyFace::PositiveZ => (3, 1),
            SkyFace::NegativeZ => (1, 1),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::SkyFace;

    #[test]
    fn each_face_looks_out_along_its_axis_with_right_then_up_turning_inward() {
        for (index, face) in SkyFace::ALL.into_iter().enumerate() {
            assert_eq!(face.index(), index);

            // Right, up, and back toward the eye make a right-handed frame.
            assert_eq!(face.right().cross(face.up()), -face.forward());
        }
    }

    #[test]
    fn the_cross_holds_each_face_in_its_own_square() {
        let mut squares: Vec<_> = SkyFace::ALL.map(SkyFace::cross_square).to_vec();
        squares.sort();
        squares.dedup();

        assert_eq!(squares.len(), 6);
        assert!(squares.iter().all(|&(column, row)| column < 4 && row < 3));
    }

    #[test]
    fn neighbors_in_the_cross_share_an_edge_on_the_sky() {
        let top = SkyFace::PositiveY;
        let front = SkyFace::NegativeZ;
        let right = SkyFace::PositiveX;

        // The top's bottom edge meets the front's top edge.
        assert_eq!(top.forward() - top.up(), front.forward() + front.up());

        // The front's right edge meets the right face's left edge.
        assert_eq!(
            front.forward() + front.right(),
            right.forward() - right.right()
        );
    }
}
