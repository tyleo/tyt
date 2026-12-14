use crate::Vector;

/// Each face's forward, right, and up as seen from inside the cube, in the
/// order +X, -X, +Y, -Y, +Z, -Z.
pub const FACE_BASES: [[Vector; 3]; 6] = [
    [
        Vector::new(1.0, 0.0, 0.0),
        Vector::new(0.0, 0.0, 1.0),
        Vector::new(0.0, 1.0, 0.0),
    ],
    [
        Vector::new(-1.0, 0.0, 0.0),
        Vector::new(0.0, 0.0, -1.0),
        Vector::new(0.0, 1.0, 0.0),
    ],
    [
        Vector::new(0.0, 1.0, 0.0),
        Vector::new(1.0, 0.0, 0.0),
        Vector::new(0.0, 0.0, 1.0),
    ],
    [
        Vector::new(0.0, -1.0, 0.0),
        Vector::new(1.0, 0.0, 0.0),
        Vector::new(0.0, 0.0, -1.0),
    ],
    [
        Vector::new(0.0, 0.0, 1.0),
        Vector::new(-1.0, 0.0, 0.0),
        Vector::new(0.0, 1.0, 0.0),
    ],
    [
        Vector::new(0.0, 0.0, -1.0),
        Vector::new(1.0, 0.0, 0.0),
        Vector::new(0.0, 1.0, 0.0),
    ],
];
