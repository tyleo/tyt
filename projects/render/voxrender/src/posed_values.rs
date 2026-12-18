use crate::Result;
use branded_id::U32Id;
use std::collections::{HashMap, HashSet};
use voxcore::{
    BVoxMaterial, BVoxPalette, Error as VoxError, VoxClipPose, VoxExt, VoxMain, VoxPropertyValue,
};

/// The material values a pose drives, keyed by palette, material, and
/// property name.
pub struct PosedValues<'a> {
    values: HashMap<(U32Id<BVoxPalette>, U32Id<BVoxMaterial>, &'a str), &'a VoxPropertyValue>,

    /// The palette and property of each value.
    properties: HashSet<(U32Id<BVoxPalette>, &'a str)>,
}

impl<'a> PosedValues<'a> {
    /// The values `pose` drives, keyed by where `main` shows them. Errors
    /// when `pose` drives a palette, material, or property `main` lacks.
    pub fn new<T: VoxExt>(main: &'a VoxMain<T>, pose: &'a VoxClipPose) -> Result<Self> {
        let values: HashMap<_, _> = pose
            .material_values
            .iter()
            .map(|material_value| {
                let Some(palette) = main.palette(material_value.palette_id) else {
                    return Err(VoxError::UnknownPalette {
                        palette_id: material_value.palette_id,
                    }
                    .into());
                };

                if !palette.contains_material(material_value.material_id) {
                    return Err(VoxError::UnknownMaterial {
                        material_id: material_value.material_id,
                    }
                    .into());
                }

                let Some(property) = palette.property(material_value.property_id) else {
                    return Err(VoxError::UnknownProperty {
                        property_id: material_value.property_id,
                    }
                    .into());
                };

                Ok((
                    (
                        material_value.palette_id,
                        material_value.material_id,
                        property.name.as_str(),
                    ),
                    &material_value.value,
                ))
            })
            .collect::<Result<_>>()?;

        let properties = values
            .keys()
            .map(|&(palette_id, _, property)| (palette_id, property))
            .collect();

        Ok(PosedValues { values, properties })
    }

    /// The value driven for `property` of material `material_id` of palette
    /// `palette_id`, or `None` when the pose leaves it alone.
    pub fn get(
        &self,
        palette_id: U32Id<BVoxPalette>,
        material_id: U32Id<BVoxMaterial>,
        property: &str,
    ) -> Option<&'a VoxPropertyValue> {
        self.values
            .get(&(palette_id, material_id, property))
            .copied()
    }

    /// Whether the pose drives `property` of palette `palette_id` for any
    /// material.
    pub fn drives(&self, palette_id: U32Id<BVoxPalette>, property: &str) -> bool {
        self.properties.contains(&(palette_id, property))
    }

    /// The palette, material, and property name of each driven value.
    pub fn keys(&self) -> impl Iterator<Item = (U32Id<BVoxPalette>, U32Id<BVoxMaterial>, &'a str)> {
        self.values.keys().copied()
    }
}
