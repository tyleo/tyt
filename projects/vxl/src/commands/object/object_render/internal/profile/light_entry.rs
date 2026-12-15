use crate::{
    NamedCliValue, PositiveF64,
    commands::{
        LightKind, NonNegativeF64, PositionTransformEntry, RotationTransformEntry,
        SpotTransformEntry, SrgbColor,
    },
};
use serde::Deserialize;
use ty_math::TySrgbU8;
use voxsmith::operations::object::RenderShadow;

/// A profile's light. Its `kind` mirrors `--light`.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum LightEntry {
    Directional {
        /// Mirrors `--light-frame` and a rotation flag.
        transform: Option<RotationTransformEntry>,

        /// Mirrors `--light-shadow`.
        #[serde(default = "per_corner")]
        shadow: NamedCliValue<RenderShadow>,

        /// Mirrors `--light-color`.
        #[serde(default = "white")]
        color: SrgbColor,

        /// Mirrors `--light-strength`.
        #[serde(default = "unit_strength")]
        strength: NonNegativeF64,
    },

    Point {
        /// Mirrors `--light-frame` and `--light-position`, or `--light-orbit`
        /// for the whole element.
        transform: Option<PositionTransformEntry>,

        /// Mirrors `--light-shadow`.
        #[serde(default = "per_corner")]
        shadow: NamedCliValue<RenderShadow>,

        /// Mirrors `--light-color`.
        #[serde(default = "white")]
        color: SrgbColor,

        /// Mirrors `--light-strength`.
        #[serde(default = "unit_strength")]
        strength: NonNegativeF64,

        /// Mirrors `--light-range`, in meters. Without it, the light has no cutoff.
        range: Option<PositiveF64>,
    },

    #[serde(rename_all = "camelCase")]
    Spot {
        /// Mirrors `--light-frame`, `--light-position`, and a rotation flag,
        /// or `--light-orbit` for the whole element.
        transform: Option<SpotTransformEntry>,

        /// Mirrors `--light-shadow`.
        #[serde(default = "per_corner")]
        shadow: NamedCliValue<RenderShadow>,

        /// Mirrors `--light-color`.
        #[serde(default = "white")]
        color: SrgbColor,

        /// Mirrors `--light-strength`.
        #[serde(default = "unit_strength")]
        strength: NonNegativeF64,

        /// Mirrors `--light-range`, in meters. Without it, the light has no cutoff.
        range: Option<PositiveF64>,

        /// Mirrors `--light-cone`'s inner angle, in degrees.
        #[serde(default = "gltf_inner_cone")]
        inner_cone: NonNegativeF64,

        /// Mirrors `--light-cone`'s outer angle, in degrees.
        #[serde(default = "gltf_outer_cone")]
        outer_cone: NonNegativeF64,
    },

    Hemisphere {
        /// Mirrors `--light-sky`.
        #[serde(default = "white")]
        sky: SrgbColor,

        /// Mirrors `--light-ground`.
        #[serde(default = "white")]
        ground: SrgbColor,

        /// Mirrors `--light-strength`.
        #[serde(default = "unit_strength")]
        strength: NonNegativeF64,
    },
}

impl LightEntry {
    /// A light of `kind` holding the defaults, with no transform and no
    /// range.
    pub(crate) fn defaults(kind: LightKind) -> LightEntry {
        match kind {
            LightKind::Directional => LightEntry::Directional {
                transform: None,
                shadow: per_corner(),
                color: white(),
                strength: unit_strength(),
            },

            LightKind::Point => LightEntry::Point {
                transform: None,
                shadow: per_corner(),
                color: white(),
                strength: unit_strength(),
                range: None,
            },

            LightKind::Spot => LightEntry::Spot {
                transform: None,
                shadow: per_corner(),
                color: white(),
                strength: unit_strength(),
                range: None,
                inner_cone: gltf_inner_cone(),
                outer_cone: gltf_outer_cone(),
            },

            LightKind::Hemisphere => LightEntry::Hemisphere {
                sky: white(),
                ground: white(),
                strength: unit_strength(),
            },
        }
    }

    /// The light's kind.
    pub(crate) fn kind(&self) -> LightKind {
        match self {
            LightEntry::Directional { .. } => LightKind::Directional,
            LightEntry::Point { .. } => LightKind::Point,
            LightEntry::Spot { .. } => LightKind::Spot,
            LightEntry::Hemisphere { .. } => LightKind::Hemisphere,
        }
    }
}

/// The shadow granularity of a light that sets none, picked because it reads
/// as one look with the corner occlusion and the standalone tier computes it
/// exactly.
fn per_corner() -> NamedCliValue<RenderShadow> {
    NamedCliValue(RenderShadow::PerCorner)
}

/// The color of a light that sets none.
fn white() -> SrgbColor {
    SrgbColor(TySrgbU8::new(255, 255, 255))
}

/// The strength of a light that sets none, which leaves its color as it is.
fn unit_strength() -> NonNegativeF64 {
    NonNegativeF64(1.0)
}

/// glTF's default inner cone half-angle, in degrees.
fn gltf_inner_cone() -> NonNegativeF64 {
    NonNegativeF64(0.0)
}

/// glTF's default outer cone half-angle, in degrees.
fn gltf_outer_cone() -> NonNegativeF64 {
    NonNegativeF64(45.0)
}
