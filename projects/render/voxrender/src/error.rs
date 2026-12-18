use crate::{
    BRenderLight, BRenderMaterial, BRenderPlacement, BRenderView, GRID_RANGE_BITS, SkyFace,
};
use branded_id::U32Id;
use std::{
    error::Error as StdError,
    fmt::{Display, Formatter, Result as FmtResult},
};
use voxcore::{BVoxHierarchyNode, BVoxObject, BVoxVoxel, Error as VoxError, VoxObject};

/// An error from voxrender.
#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    /// voxcore refused a read of the flattened document.
    Vox { error: VoxError },

    /// An object grid of this many cells would exceed
    /// [`MAX_GRID_CELLS`](VoxObject::MAX_GRID_CELLS).
    GridCellCap { cells: u64 },

    /// A flatten named an object that is not one of the document's.
    UnknownVoxObject { object_id: U32Id<BVoxObject> },

    /// A flatten read a shaded property whose value pool is not the kind the
    /// contract reads: floats for a scalar, float vectors for a color.
    MaterialPropertyKind { property: String },

    /// A flatten's scene scale is not finite and positive.
    SceneScale { scene_scale: f64 },

    /// A pose shows a frame that node `node_id` does not hold, either past a
    /// flipbook's last frame or on a node that is no flipbook.
    PoseFrame {
        node_id: U32Id<BVoxHierarchyNode>,

        frame: usize,
    },

    /// A render asked for an image with a zero side.
    ImageSide { width: u32, height: u32 },

    /// A sheet was asked to tile no image.
    EmptySheet,

    /// A sheet's tile differs in size from its first tile.
    SheetTileSize {
        width: u32,
        height: u32,
        first_width: u32,
        first_height: u32,
    },

    /// A mutation named a material that is not one of the scene's.
    UnknownMaterial { material_id: U32Id<BRenderMaterial> },

    /// A mutation named an object that is not one of the scene's.
    UnknownObject { object_id: U32Id<BVoxObject> },

    /// A retain named an object the scene already holds.
    DuplicateObject { object_id: U32Id<BVoxObject> },

    /// A mutation named a placement that is not one of the scene's.
    UnknownPlacement {
        placement_id: U32Id<BRenderPlacement>,
    },

    /// A mutation named a light that is not one of the scene's.
    UnknownLight { light_id: U32Id<BRenderLight> },

    /// A mutation named a view that is not one of the scene's.
    UnknownView { view_id: U32Id<BRenderView> },

    /// A mutation named a voxel outside its object's grid.
    UnknownVoxel { voxel_id: U32Id<BVoxVoxel> },

    /// A read named a voxel that holds no material.
    DeadVoxel { voxel_id: U32Id<BVoxVoxel> },

    /// A retained object's voxel references a material that is not one of
    /// the scene's.
    VoxelMaterialRef {
        voxel_id: U32Id<BVoxVoxel>,

        material_id: U32Id<BRenderMaterial>,
    },

    /// A release found the material still sampled by these objects' voxels.
    MaterialInUse {
        material_id: U32Id<BRenderMaterial>,

        object_ids: Vec<U32Id<BVoxObject>>,
    },

    /// A release found the object still placed by these placements.
    ObjectInUse {
        object_id: U32Id<BVoxObject>,

        placement_ids: Vec<U32Id<BRenderPlacement>>,
    },

    /// A material's value for `property` is outside the range its name in
    /// voxcore's `material` module fixes, or is not finite.
    MaterialOutOfRange { property: String },

    /// A placement's position or scale is not finite.
    NonFinitePlacement,

    /// A placement's scale has a zero component.
    ZeroPlacementScale,

    /// A placement's rotation is not unit length.
    NonUnitPlacementRotation,

    /// A light's position, color, strength, range, or cone angle is not
    /// finite.
    NonFiniteLight,

    /// A directional or spot light's rotation is not unit length.
    NonUnitLightRotation,

    /// A light's color has a negative component or its strength is
    /// negative.
    NegativeLight,

    /// A point or spot light's range is not positive.
    NonPositiveLightRange { range: f64 },

    /// A spot light's cone angles are not ordered from zero, through the
    /// inner angle, to an outer angle of at most a quarter turn.
    SpotCone { inner_cone: f64, outer_cone: f64 },

    /// A view's position is not finite.
    NonFiniteView,

    /// A view's rotation is not unit length.
    NonUnitViewRotation,

    /// A field of view is not within `(0, pi)`.
    FieldOfViewOutOfRange { fov: f64 },

    /// A perspective view's edges are not finite with its left under its
    /// right and its down under its up.
    ViewEdges {
        left: f64,
        right: f64,
        up: f64,
        down: f64,
    },

    /// An orthographic view's scale is not finite and positive.
    ViewScale { scale: f64 },

    /// A bloom's strength is not finite and zero or more.
    BloomStrength { strength: f64 },

    /// A bloom's radius is not finite and positive.
    BloomRadius { radius: f64 },

    /// A bloom's threshold is not finite and zero or more.
    BloomThreshold { threshold: f64 },

    /// A sky's face width is not a power of two.
    SkyFaceWidth { face_width: u32 },

    /// A sky's face holds other than `face_width` squared pixels.
    SkyFaceLength {
        face: SkyFace,
        face_width: u32,
        length: usize,
    },

    /// The pixel at column `x` and row `y` of a sky's face is not opaque.
    SkyNotOpaque { face: SkyFace, x: u32, y: u32 },

    /// A sky's equirectangular width is not a power of two of at least 2.
    SkyEquirectWidth { width: u32 },

    /// A sky's equirectangular image holds other than `width` by `width / 2`
    /// pixels.
    SkyEquirectLength { width: u32, length: usize },

    /// The pixel at column `x` and row `y` of a sky's equirectangular image
    /// is not opaque.
    SkyEquirectNotOpaque { x: u32, y: u32 },

    /// A sky's strength is not finite and zero or more.
    SkyStrength { strength: f64 },

    /// A sky sprite's image is zero pixels wide.
    SpriteSide { sprite: usize },

    /// A sky sprite's image holds other than `side` squared pixels.
    SpriteImageLength {
        sprite: usize,
        side: u32,
        length: usize,
    },

    /// A sky sprite's width is not within `(0, pi)` radians.
    SpriteWidth { sprite: usize, width: f64 },

    /// A sky sprite's rotation is not unit length.
    NonUnitSpriteRotation { sprite: usize },

    /// A sky sprite follows a light that is not directional.
    SpriteLightKind { light_id: U32Id<BRenderLight> },

    /// A release found the light still followed by a sky sprite.
    LightInUse { light_id: U32Id<BRenderLight> },

    /// An output's backdrop differs in size from its image.
    BackdropSize {
        width: u32,
        height: u32,
        image_width: u32,
        image_height: u32,
    },

    /// A ray's origin or a light lies out of this placement's grid
    /// [range](crate::GRID_RANGE_BITS).
    GridRange {
        placement_id: U32Id<BRenderPlacement>,
    },
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        // Ids print as their bare `u32`: a branded id's `Display` carries the
        // brand name, which the surrounding wording already gives.
        match self {
            Error::Vox { error } => write!(f, "voxcore: {error}"),

            Error::GridCellCap { cells } => write!(
                f,
                "a {cells}-cell grid exceeds the {}-cell dense cap",
                VoxObject::MAX_GRID_CELLS
            ),

            Error::UnknownVoxObject { object_id } => {
                write!(f, "object {object_id} is not one of the document's")
            }

            Error::MaterialPropertyKind { property } => write!(
                f,
                "property {property} is not the kind the render contract reads"
            ),

            Error::PoseFrame { node_id, frame } => write!(
                f,
                "a pose shows frame {frame} of node {node_id}, which holds no such frame"
            ),

            Error::SceneScale { scene_scale } => {
                write!(f, "scene scale {scene_scale} is not finite and positive")
            }

            Error::ImageSide { width, height } => {
                write!(f, "a {width} by {height} image has a zero side")
            }

            Error::EmptySheet => write!(f, "a sheet tiles at least one image"),

            Error::SheetTileSize {
                width,
                height,
                first_width,
                first_height,
            } => write!(
                f,
                "a {width} by {height} tile differs from the sheet's first tile, which is \
                 {first_width} by {first_height}"
            ),

            Error::UnknownMaterial { material_id } => {
                write!(f, "material {material_id} is not one of the scene's")
            }

            Error::UnknownObject { object_id } => {
                write!(f, "object {object_id} is not one of the scene's")
            }

            Error::DuplicateObject { object_id } => {
                write!(f, "object {object_id} is already one of the scene's")
            }

            Error::UnknownPlacement { placement_id } => {
                write!(f, "placement {placement_id} is not one of the scene's")
            }

            Error::UnknownLight { light_id } => {
                write!(f, "light {light_id} is not one of the scene's")
            }

            Error::UnknownView { view_id } => {
                write!(f, "view {view_id} is not one of the scene's")
            }

            Error::UnknownVoxel { voxel_id } => {
                write!(f, "voxel {voxel_id} is outside the grid")
            }

            Error::DeadVoxel { voxel_id } => {
                write!(f, "voxel {voxel_id} holds no material")
            }

            Error::VoxelMaterialRef {
                voxel_id,
                material_id,
            } => write!(
                f,
                "voxel {voxel_id} samples material {material_id}, which is not one of the scene's"
            ),

            Error::MaterialInUse {
                material_id,
                object_ids,
            } => write!(
                f,
                "material {} is still sampled by {} object(s)",
                material_id,
                object_ids.len()
            ),

            Error::ObjectInUse {
                object_id,
                placement_ids,
            } => write!(
                f,
                "object {} is still placed by {} placement(s)",
                object_id,
                placement_ids.len()
            ),

            Error::MaterialOutOfRange { property } => {
                write!(f, "material property {property} is outside its range")
            }

            Error::NonFinitePlacement => write!(f, "a placement's transform is not finite"),

            Error::ZeroPlacementScale => write!(f, "a placement's scale has a zero component"),

            Error::NonUnitPlacementRotation => {
                write!(f, "a placement's rotation is not unit length")
            }

            Error::NonFiniteLight => write!(f, "a light's values are not finite"),

            Error::NonUnitLightRotation => write!(f, "a light's rotation is not unit length"),

            Error::NegativeLight => write!(f, "a light's color or strength is negative"),

            Error::NonPositiveLightRange { range } => {
                write!(f, "light range {range} is not positive")
            }

            Error::SpotCone {
                inner_cone,
                outer_cone,
            } => write!(
                f,
                "spot cone angles {inner_cone} and {outer_cone} radians are not ordered from 0 \
                 through the inner to an outer of at most pi/2"
            ),

            Error::NonFiniteView => write!(f, "a view's position is not finite"),

            Error::NonUnitViewRotation => write!(f, "a view's rotation is not unit length"),

            Error::FieldOfViewOutOfRange { fov } => {
                write!(f, "field of view {fov} is not within (0, pi) radians")
            }

            Error::ViewEdges {
                left,
                right,
                up,
                down,
            } => write!(
                f,
                "a view's edges are not finite with left {left} under right {right} and down \
                 {down} under up {up}"
            ),

            Error::ViewScale { scale } => {
                write!(f, "view scale {scale} is not finite and positive")
            }

            Error::BloomStrength { strength } => {
                write!(
                    f,
                    "bloom strength {strength} is not finite and zero or more"
                )
            }

            Error::BloomRadius { radius } => {
                write!(f, "bloom radius {radius} is not finite and positive")
            }

            Error::BloomThreshold { threshold } => {
                write!(
                    f,
                    "bloom threshold {threshold} is not finite and zero or more"
                )
            }

            Error::SkyFaceWidth { face_width } => {
                write!(f, "sky face width {face_width} is not a power of two")
            }

            Error::SkyFaceLength {
                face,
                face_width,
                length,
            } => write!(
                f,
                "the sky's {face} face holds {length} pixels, not {face_width} by {face_width}"
            ),

            Error::SkyNotOpaque { face, x, y } => write!(
                f,
                "the sky's {face} face is not opaque at column {x} and row {y}"
            ),

            Error::SkyEquirectWidth { width } => write!(
                f,
                "sky equirectangular width {width} is not a power of two of at least 2"
            ),

            Error::SkyEquirectLength { width, length } => write!(
                f,
                "the sky's equirectangular image holds {length} pixels, not {width} by {}",
                width / 2
            ),

            Error::SkyEquirectNotOpaque { x, y } => write!(
                f,
                "the sky's equirectangular image is not opaque at column {x} and row {y}"
            ),

            Error::SkyStrength { strength } => {
                write!(f, "sky strength {strength} is not finite and zero or more")
            }

            Error::SpriteSide { sprite } => {
                write!(f, "sky sprite {sprite}'s image is zero pixels wide")
            }

            Error::SpriteImageLength {
                sprite,
                side,
                length,
            } => write!(
                f,
                "sky sprite {sprite}'s image holds {length} pixels, not {side} by {side}"
            ),

            Error::SpriteWidth { sprite, width } => write!(
                f,
                "sky sprite {sprite}'s width {width} is not within (0, pi) radians"
            ),

            Error::NonUnitSpriteRotation { sprite } => {
                write!(f, "sky sprite {sprite}'s rotation is not unit length")
            }

            Error::SpriteLightKind { light_id } => write!(
                f,
                "a sky sprite follows light {light_id}, which is not directional"
            ),

            Error::LightInUse { light_id } => {
                write!(f, "light {light_id} is still followed by a sky sprite")
            }

            Error::BackdropSize {
                width,
                height,
                image_width,
                image_height,
            } => write!(
                f,
                "a {width} by {height} backdrop differs from its {image_width} by {image_height} \
                 image"
            ),

            Error::GridRange { placement_id } => write!(
                f,
                "a ray or light lies 2^{GRID_RANGE_BITS} or more cells from placement \
                 {placement_id}'s grid"
            ),
        }
    }
}

impl StdError for Error {}

impl From<VoxError> for Error {
    fn from(error: VoxError) -> Self {
        Error::Vox { error }
    }
}
