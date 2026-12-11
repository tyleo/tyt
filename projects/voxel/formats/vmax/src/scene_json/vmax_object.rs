use crate::{VMaxDiscarded, VMaxValue};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// A single object in a Voxel Max scene.
#[derive(Clone, Debug, Default, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct VMaxObject {
    /// Display name (`n`).
    #[cfg_attr(feature = "serde", serde(rename = "n", default))]
    pub name: String,

    /// Filename of the object's `contents*.vmaxb` payload.
    #[cfg_attr(feature = "serde", serde(default))]
    pub data: String,

    /// Filename of the object's `palette*.png` color table (`pal`).
    #[cfg_attr(feature = "serde", serde(rename = "pal", default))]
    pub palette: String,

    /// Filename of the object's `*.vmaxhb` undo history (`hist`).
    #[cfg_attr(feature = "serde", serde(rename = "hist", default))]
    pub history: String,

    /// Node id.
    #[cfg_attr(feature = "serde", serde(default))]
    pub id: String,

    /// Parent group id (`pid`), or `None` at the root.
    #[cfg_attr(
        feature = "serde",
        serde(rename = "pid", skip_serializing_if = "Option::is_none", default)
    )]
    pub parent_id: Option<String>,

    /// Hidden flag; present on some nodes.
    #[cfg_attr(
        feature = "serde",
        serde(rename = "h", skip_serializing_if = "Option::is_none", default)
    )]
    pub hidden: Option<bool>,

    /// Position (`t_p`).
    #[cfg_attr(
        feature = "serde",
        serde(rename = "t_p", serialize_with = "crate::finite")
    )]
    pub position: [f64; 3],

    /// Rotation as an `[x, y, z, angle]` axis-angle (`t_r`).
    #[cfg_attr(
        feature = "serde",
        serde(rename = "t_r", serialize_with = "crate::finite")
    )]
    pub rotation: [f64; 4],

    /// Scale (`t_s`).
    #[cfg_attr(
        feature = "serde",
        serde(rename = "t_s", serialize_with = "crate::finite")
    )]
    pub scale: [f64; 3],

    /// Hierarchy sort/path triple.
    #[cfg_attr(feature = "serde", serde(default))]
    pub ind: [i64; 3],

    /// Whether the node is selected: editor state, never written.
    #[cfg_attr(feature = "serde", serde(default, skip_serializing))]
    pub s: Option<VMaxDiscarded>,

    /// Transform-anchor token.
    #[cfg_attr(feature = "serde", serde(default))]
    pub t_al: String,

    /// Transform pivot-axis token.
    #[cfg_attr(feature = "serde", serde(default))]
    pub t_pa: String,

    /// Transform pivot-face token.
    #[cfg_attr(feature = "serde", serde(default))]
    pub t_pf: String,

    /// Transform pivot-offset; shape varies, kept as untyped [`VMaxValue`]
    /// (round-trips unchanged).
    #[cfg_attr(
        feature = "serde",
        serde(
            skip_serializing_if = "Option::is_none",
            default,
            serialize_with = "crate::json_value"
        )
    )]
    pub t_po: Option<VMaxValue>,

    /// Center of the object's voxel bounds in model space.
    #[cfg_attr(
        feature = "serde",
        serde(rename = "e_c", default, serialize_with = "crate::finite")
    )]
    pub center: [f64; 3],

    /// Min corner of the object's voxel bounds, relative to
    /// [`center`](Self::center). Absolute box min is `center + bounds_min`.
    #[cfg_attr(
        feature = "serde",
        serde(
            rename = "e_mi",
            skip_serializing_if = "Option::is_none",
            default,
            serialize_with = "crate::finite"
        )
    )]
    pub bounds_min: Option<[f64; 3]>,

    /// Max corner of the object's voxel bounds, relative to
    /// [`center`](Self::center). Absolute box max is `center + bounds_max`.
    #[cfg_attr(
        feature = "serde",
        serde(
            rename = "e_ma",
            skip_serializing_if = "Option::is_none",
            default,
            serialize_with = "crate::finite"
        )
    )]
    pub bounds_max: Option<[f64; 3]>,

    /// The pivot reference an imported joint fixes its pivot to (`t_prp`):
    /// editor state, which a scene rebuilt from voxels leaves out.
    #[cfg_attr(
        feature = "serde",
        serde(
            skip_serializing_if = "Option::is_none",
            default,
            serialize_with = "crate::finite"
        )
    )]
    pub t_prp: Option<[f64; 3]>,

    /// The cached center of mass (`e_cm`), which Voxel Max recomputes after a
    /// load.
    #[cfg_attr(
        feature = "serde",
        serde(
            skip_serializing_if = "Option::is_none",
            default,
            serialize_with = "crate::finite"
        )
    )]
    pub e_cm: Option<[f64; 3]>,

    /// The version of the cached center of mass (`e_cmv`). Voxel Max honors
    /// `e_cm` only at version 2.
    #[cfg_attr(
        feature = "serde",
        serde(skip_serializing_if = "Option::is_none", default)
    )]
    pub e_cmv: Option<i64>,

    /// The cached voxel count (`e_vc`), which Voxel Max recomputes after a
    /// load.
    #[cfg_attr(
        feature = "serde",
        serde(skip_serializing_if = "Option::is_none", default)
    )]
    pub e_vc: Option<i64>,

    /// The cached mass (`e_vm`), present when it differs from the voxel
    /// count.
    #[cfg_attr(
        feature = "serde",
        serde(
            skip_serializing_if = "Option::is_none",
            default,
            serialize_with = "crate::finite"
        )
    )]
    pub e_vm: Option<f64>,
}
