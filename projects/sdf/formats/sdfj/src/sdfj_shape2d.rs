use crate::{SdfjAxes2d, SdfjCaps, SdfjRectCorners, SdfjSplineCurve, SdfjTextAlign};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use std::num::NonZeroU32;

/// A 2D shape: an entry of
/// [`SdfjRuntimeState::shapes2d`](crate::SdfjRuntimeState::shapes2d). `kind`
/// holds the call.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(
        tag = "kind",
        rename_all = "camelCase",
        rename_all_fields = "camelCase",
        deny_unknown_fields
    )
)]
pub enum SdfjShape2d {
    /// A band along a circle between two angles.
    Arc {
        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        center: [f64; 2],

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        radius: f64,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        from_degrees: f64,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        to_degrees: f64,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        width: f64,

        #[cfg_attr(feature = "serde", serde(default = "round_caps"))]
        caps: SdfjCaps,
    },

    /// A rectangle topped with a half circle.
    Arch {
        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        min: [f64; 2],

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        max: [f64; 2],
    },

    /// A circle.
    Circle {
        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        center: [f64; 2],

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        radius: f64,
    },

    /// An ellipse.
    Ellipse {
        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        center: [f64; 2],

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        radii: [f64; 2],
    },

    /// The area every shape covers.
    Intersect { shapes: Vec<u32> },

    /// A shape and its reflections across the axes.
    Mirror {
        shape: u32,

        axes: SdfjAxes2d,

        #[cfg_attr(feature = "serde", serde(default, serialize_with = "crate::finite"))]
        center: [f64; 2],
    },

    /// A regular polygon.
    Ngon {
        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        center: [f64; 2],

        sides: NonZeroU32,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        radius: f64,
    },

    /// Grows or shrinks a shape.
    Offset {
        shape: u32,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        distance: f64,
    },

    /// A closed outline.
    Polygon {
        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        points: Vec<[f64; 2]>,
    },

    /// An open line with a width.
    Polyline {
        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        points: Vec<[f64; 2]>,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        width: f64,
    },

    /// A rectangle between two corners.
    Rect {
        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        min: [f64; 2],

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        max: [f64; 2],

        #[cfg_attr(feature = "serde", serde(default = "square_corners"))]
        corners: SdfjRectCorners,
    },

    /// Copies a shape along each axis.
    Repeat {
        shape: u32,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        step: [f64; 2],

        count: [NonZeroU32; 2],
    },

    /// Copies a shape around a center.
    RepeatPolar {
        shape: u32,

        count: NonZeroU32,

        #[cfg_attr(feature = "serde", serde(default, serialize_with = "crate::finite"))]
        center: [f64; 2],
    },

    /// Turns a shape.
    Rotate {
        shape: u32,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        degrees: f64,

        #[cfg_attr(feature = "serde", serde(default, serialize_with = "crate::finite"))]
        pivot: [f64; 2],
    },

    /// Scales a shape by a factor per axis.
    Scale {
        shape: u32,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        factor: [f64; 2],

        #[cfg_attr(feature = "serde", serde(default, serialize_with = "crate::finite"))]
        pivot: [f64; 2],
    },

    /// A slice of a circle between two angles.
    Sector {
        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        center: [f64; 2],

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        radius: f64,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        from_degrees: f64,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        to_degrees: f64,
    },

    /// Keeps a shape's outer wall and hollows the rest.
    Shell {
        shape: u32,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        thickness: f64,
    },

    /// An intersection with rounded corners.
    SmoothIntersect {
        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        radius: f64,

        shapes: Vec<u32>,
    },

    /// A subtraction with rounded corners.
    SmoothSubtract {
        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        radius: f64,

        base: u32,

        cutters: Vec<u32>,
    },

    /// A union with filleted corners.
    SmoothUnion {
        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        radius: f64,

        shapes: Vec<u32>,
    },

    /// A smooth curve through points, closed into an outline or open with a
    /// width.
    Spline {
        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        points: Vec<[f64; 2]>,

        #[cfg_attr(feature = "serde", serde(default = "closed_curve"))]
        curve: SdfjSplineCurve,
    },

    /// A star.
    Star {
        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        center: [f64; 2],

        points: NonZeroU32,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        outer_radius: f64,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        inner_radius: f64,
    },

    /// A base shape with the cutters removed.
    Subtract { base: u32, cutters: Vec<u32> },

    /// A line of text in a font of
    /// [`SdfjRuntimeState::fonts`](crate::SdfjRuntimeState::fonts).
    Text {
        font: u32,

        string: String,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        size: f64,

        #[cfg_attr(feature = "serde", serde(default = "start_align"))]
        align: SdfjTextAlign,
    },

    /// Moves a shape.
    Translate {
        shape: u32,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        offset: [f64; 2],
    },

    /// The area any shape covers.
    Union { shapes: Vec<u32> },

    /// A pointed lens between two points.
    Vesica {
        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        a: [f64; 2],

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        b: [f64; 2],

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        width: f64,
    },
}

#[cfg(feature = "serde")]
fn closed_curve() -> SdfjSplineCurve {
    SdfjSplineCurve::Closed {}
}

#[cfg(feature = "serde")]
fn round_caps() -> SdfjCaps {
    SdfjCaps::Round
}

#[cfg(feature = "serde")]
fn square_corners() -> SdfjRectCorners {
    SdfjRectCorners::Round { radius: 0.0 }
}

#[cfg(feature = "serde")]
fn start_align() -> SdfjTextAlign {
    SdfjTextAlign::Start
}
