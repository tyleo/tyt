use crate::{Error, PosedValues, RenderMaterial, Result};
use branded_id::{U32Id, UsizeId};
use ty_math::TyLinSrgbaF64;
use voxcore::{
    BVoxEffectiveProperty, BVoxMaterial, BVoxValuePoolValue, BVoxVoxel, VoxEffectivePalette,
    VoxEffectiveProperty, VoxExt, VoxMain, VoxObject, VoxPropertyValue,
    color::ColorValues,
    material::{
        BASE_COLOR, EMISSIVE_COLOR, EMISSIVE_STRENGTH, IOR, METALLIC, OCCLUSION_STRENGTH,
        ROUGHNESS, TRANSMISSION,
    },
};

/// Writes a property's value into its field of a material.
type SetProperty<T> = fn(&mut RenderMaterial, T);

/// The color properties a flatten reads, each with the field it sets.
const COLORS: [(&str, SetProperty<TyLinSrgbaF64>); 2] = [
    (BASE_COLOR, |material, color| material.base_color = color),
    (EMISSIVE_COLOR, |material, color| {
        material.emissive_color = color.color
    }),
];

/// The scalar properties a flatten reads, each with the field it sets.
const SCALARS: [(&str, SetProperty<f64>); 6] = [
    (METALLIC, |material, value| material.metallic = value),
    (ROUGHNESS, |material, value| material.roughness = value),
    (TRANSMISSION, |material, value| {
        material.transmission = value
    }),
    (IOR, |material, value| material.ior = value),
    (EMISSIVE_STRENGTH, |material, value| {
        material.emissive_strength = value
    }),
    (OCCLUSION_STRENGTH, |material, value| {
        material.occlusion_strength = value
    }),
];

/// Resolves the materials of an object's live voxels by the layer-override
/// rule of its effective palette, reading the values a pose drives in place
/// of the palette's.
pub struct VoxelFlatten<'a> {
    effective: VoxEffectivePalette<'a>,

    object: &'a VoxObject,

    values: &'a PosedValues<'a>,

    /// The properties a flatten reads that the pose drives for some
    /// material.
    driven: Vec<UsizeId<BVoxEffectiveProperty>>,
}

impl<'a> VoxelFlatten<'a> {
    /// The flatten of `object` of `main` under `values`. Errors when voxcore
    /// refuses the object's effective palette.
    pub fn new<T: VoxExt>(
        main: &'a VoxMain<T>,
        object: &'a VoxObject,
        values: &'a PosedValues<'a>,
    ) -> Result<Self> {
        let effective = main.effective_palette(object)?;

        let driven = property_names()
            .filter_map(|name| effective.property_id_by_name(name))
            .filter(|&property_id| {
                let property = effective_property(&effective, property_id);

                values.drives(property.palette_id(), property.name())
            })
            .collect();

        Ok(VoxelFlatten {
            effective,
            object,
            values,
            driven,
        })
    }

    /// Fills each of `voxels`' materials, over the defaults of a property the
    /// palette does not supply. Errors when a property's value pool or a
    /// driven value is not the kind the contract reads.
    pub fn fill(&self, voxels: &mut [(U32Id<BVoxVoxel>, RenderMaterial)]) -> Result<()> {
        for (property, set) in COLORS {
            self.fill_color(property, voxels, set)?;
        }

        for (property, set) in SCALARS {
            self.fill_scalar(property, voxels, set)?;
        }

        Ok(())
    }

    /// Whether the pose drives a value the object's voxels can read.
    pub fn drives_any(&self) -> bool {
        self.driven_properties().next().is_some()
    }

    /// Whether the pose drives a value the live voxel `voxel_id` reads.
    pub fn is_driven(&self, voxel_id: U32Id<BVoxVoxel>) -> bool {
        self.driven_properties()
            .any(|property| self.value(property, voxel_id).is_some())
    }

    /// The materials the live voxel `voxel_id` holds in the layers of the
    /// properties a flatten reads, in a fixed order. Voxels of equal sources
    /// resolve to equal materials under every pose.
    pub fn sources(&self, voxel_id: U32Id<BVoxVoxel>) -> Vec<U32Id<BVoxMaterial>> {
        property_names()
            .filter_map(|name| self.effective.property_id_by_name(name))
            .map(|property_id| {
                let layer_id = effective_property(&self.effective, property_id).layer_id();

                self.object
                    .voxel_material(voxel_id, layer_id)
                    .expect("a live voxel samples a material in every layer")
            })
            .collect()
    }

    /// The properties a flatten reads that the pose drives for some material.
    fn driven_properties(&self) -> impl Iterator<Item = &VoxEffectiveProperty<'a>> {
        self.driven
            .iter()
            .map(|&property_id| effective_property(&self.effective, property_id))
    }

    /// The value the pose drives for `property` at the live voxel
    /// `voxel_id`, or `None` when the pose leaves the voxel's material alone.
    fn value(
        &self,
        property: &VoxEffectiveProperty<'_>,
        voxel_id: U32Id<BVoxVoxel>,
    ) -> Option<&'a VoxPropertyValue> {
        let material_id = self
            .object
            .voxel_material(voxel_id, property.layer_id())
            .expect("a live voxel samples a material in every layer");

        self.values
            .get(property.palette_id(), material_id, property.name())
    }

    /// Fills color property `property` into each voxel's material through
    /// `set`. Leaves the default where the palette does not supply it.
    /// Errors when its value pool or a driven value holds no color.
    fn fill_color(
        &self,
        property: &str,
        voxels: &mut [(U32Id<BVoxVoxel>, RenderMaterial)],
        set: SetProperty<TyLinSrgbaF64>,
    ) -> Result<()> {
        let Some(property_id) = self.effective.property_id_by_name(property) else {
            return Ok(());
        };

        let kind = || Error::MaterialPropertyKind {
            property: property.to_owned(),
        };
        let effective_property = effective_property(&self.effective, property_id);
        let colors = ColorValues::of(effective_property.value_pool()).ok_or_else(kind)?;
        let driven = self
            .values
            .drives(effective_property.palette_id(), effective_property.name());

        for (voxel_id, material) in voxels {
            let value = driven
                .then(|| self.value(effective_property, *voxel_id))
                .flatten();

            let color = match value {
                Some(VoxPropertyValue::Vec3Float([red, green, blue])) => {
                    TyLinSrgbaF64::new(*red, *green, *blue, 1.0)
                }

                Some(VoxPropertyValue::Vec4Float([red, green, blue, alpha])) => {
                    TyLinSrgbaF64::new(*red, *green, *blue, *alpha)
                }

                Some(_) => return Err(kind()),

                None => colors
                    .lin_srgba_f64(voxel_value_id(&self.effective, *voxel_id, property_id))
                    .expect("a material draws one of its property's values"),
            };

            set(material, color);
        }

        Ok(())
    }

    /// Fills scalar property `property` into each voxel's material through
    /// `set`. Leaves the default where the palette does not supply it.
    /// Errors when its value pool or a driven value holds no float.
    fn fill_scalar(
        &self,
        property: &str,
        voxels: &mut [(U32Id<BVoxVoxel>, RenderMaterial)],
        set: SetProperty<f64>,
    ) -> Result<()> {
        let Some(property_id) = self.effective.property_id_by_name(property) else {
            return Ok(());
        };

        let kind = || Error::MaterialPropertyKind {
            property: property.to_owned(),
        };
        let effective_property = effective_property(&self.effective, property_id);
        let values = effective_property
            .value_pool()
            .float_values()
            .ok_or_else(kind)?;
        let driven = self
            .values
            .drives(effective_property.palette_id(), effective_property.name());

        for (voxel_id, material) in voxels {
            let value = driven
                .then(|| self.value(effective_property, *voxel_id))
                .flatten();

            let value = match value {
                Some(VoxPropertyValue::Float(value)) => *value,

                Some(_) => return Err(kind()),

                None => *values
                    .get(voxel_value_id(&self.effective, *voxel_id, property_id))
                    .expect("a material draws one of its property's values"),
            };

            set(material, value);
        }

        Ok(())
    }
}

/// The names of the properties a flatten reads.
fn property_names() -> impl Iterator<Item = &'static str> {
    let colors = COLORS.into_iter().map(|(name, _)| name);

    colors.chain(SCALARS.into_iter().map(|(name, _)| name))
}

/// The resolved property `property_id`.
fn effective_property<'a, 'b>(
    effective: &'b VoxEffectivePalette<'a>,
    property_id: UsizeId<BVoxEffectiveProperty>,
) -> &'b VoxEffectiveProperty<'a> {
    effective
        .property(property_id)
        .expect("a resolved name identifies one of the effective palette's properties")
}

/// The value id the live voxel `voxel_id` reads for `property_id`.
fn voxel_value_id(
    effective: &VoxEffectivePalette<'_>,
    voxel_id: U32Id<BVoxVoxel>,
    property_id: UsizeId<BVoxEffectiveProperty>,
) -> U32Id<BVoxValuePoolValue> {
    effective
        .voxel_value_id(voxel_id, property_id)
        .expect("a live voxel samples a material holding every property of its palette")
}
