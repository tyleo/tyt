use crate::{
    Error, Result,
    dependencies::object::EncodePng,
    operations::object::{
        FileForm, Images, MeshElement, SlotProperty, SlotSource, WriteContext, check_f32_range,
        write_extras,
    },
};
use branded_id::{IdVec, IteratorExt, U32Id};
use meshdoc::{
    BMeshMaterial, MeshAlphaMode, MeshMain, MeshMaterial, MeshTextureRef,
    material::{
        ALPHA_CUTOFF, COLOR_RANGE, EMISSIVE_STRENGTH, IOR, METALLIC, NORMAL_SCALE,
        OCCLUSION_STRENGTH, ROUGHNESS, TRANSMISSION, scalar_range,
    },
};
use ty_math::{TyLinSrgbF64, TyLinSrgbaF64};
use vox_value_language::{Components, Dimension, Domain, Value};

/// Retains the record's materials into `document` in table order, each slot
/// filling its modeled field and each extra a named property.
pub fn write_materials<D: EncodePng>(
    context: &WriteContext<'_, D>,
    document: &mut MeshMain<()>,
    images: &mut Images,
) -> Result<IdVec<BMeshMaterial, U32Id<BMeshMaterial>>> {
    let WriteContext {
        record,
        run,
        streams,
        file_ids,
        ..
    } = *context;

    let mut document_ids = IdVec::default();

    for (material_id, material_record) in record.materials.iter().enumerate_ids() {
        let mut material = MeshMaterial::new(material_record.name.clone().unwrap_or_default());

        for slot in &material_record.slots {
            let element = MeshElement::Slot {
                material_id,
                property: slot.property.clone(),
            };

            let property = SlotProperty::parse(&slot.property)
                .expect("the destinations checked every slot property");

            let texture_ref = |texture_id| MeshTextureRef {
                texture_id,
                uv_stream_id: streams.stream_id(material_id, streams.bake(&element)),
            };

            match &slot.source {
                SlotSource::File(file) => {
                    let written = record
                        .files
                        .iter()
                        .find(|write| write.file == *file && write.form == FileForm::Png)
                        .expect("the streams checked every referenced file");

                    if written.value.transfer != property.transfer() {
                        return Err(Error::mesh_record(
                            element,
                            format!(
                                "references `{file}`, written as {}, and `{}` takes a {} image",
                                written.value.transfer,
                                slot.property,
                                property.transfer()
                            ),
                        ));
                    }

                    let texture_id =
                        images.reference(document, file, file_ids[file], streams.bake(&element))?;

                    set_texture(&mut material, property, texture_ref(texture_id));
                }

                SlotSource::Value(_) if property.is_texture() => {
                    let texture_id =
                        images.embed(context, document, &element, property.transfer())?;

                    set_texture(&mut material, property, texture_ref(texture_id));
                }

                SlotSource::Value(_) => {
                    let value = run.value(run.destination(&element))?;

                    set_factor(&mut material, property, &slot.property, &element, &value)?;
                }
            }
        }

        material.properties = write_extras(
            context,
            document,
            images,
            &material_record.extras,
            |name| MeshElement::MaterialExtra {
                material_id,
                name: name.to_owned(),
            },
            |bake| streams.stream_id(material_id, bake),
        )?;

        document_ids.push(document.retain_material(material)?);
    }

    Ok(document_ids)
}

/// Points the texture slot `property` of `material` at `texture_ref`.
fn set_texture(material: &mut MeshMaterial, property: SlotProperty, texture_ref: MeshTextureRef) {
    let slot = match property {
        SlotProperty::BaseColorTexture => &mut material.base_color_texture,
        SlotProperty::EmissiveTexture => &mut material.emissive_texture,
        SlotProperty::MetallicRoughnessTexture => &mut material.metallic_roughness_texture,
        SlotProperty::NormalTexture => &mut material.normal_texture,
        SlotProperty::OcclusionTexture => &mut material.occlusion_texture,
        SlotProperty::TransmissionTexture => &mut material.transmission_texture,
        _ => unreachable!("a factor takes no texture"),
    };

    *slot = Some(texture_ref);
}

/// Sets the factor `property`, named `name`, of `material` to the plain
/// `value`. Errors from `element` on a value of the wrong shape or outside the
/// field's range.
fn set_factor(
    material: &mut MeshMaterial,
    property: SlotProperty,
    name: &str,
    element: &MeshElement,
    value: &Value,
) -> Result<()> {
    let (takes, width) = match property {
        SlotProperty::AlphaMode => ("string", Dimension::Vec1),
        SlotProperty::BaseColorFactor => ("f64 vec4", Dimension::Vec4),
        SlotProperty::DoubleSided => ("bool", Dimension::Vec1),
        SlotProperty::EmissiveFactor => ("f64 vec3", Dimension::Vec3),
        _ => ("f64 vec1", Dimension::Vec1),
    };

    let wrong_shape = || {
        Error::mesh_record(
            element.clone(),
            format!(
                "is a {}, and `{name}` takes a plain {takes}",
                value.to_type()
            ),
        )
    };

    if value.domain() != Domain::Plain || value.dimension() != width {
        return Err(wrong_shape());
    }

    let in_range = |key: &str, component: f64| -> Result<f64> {
        let range = match key {
            "color" => COLOR_RANGE,
            _ => scalar_range(key).expect("every scalar factor has a range"),
        };

        if range.contains(component) {
            check_f32_range(element, component)
        } else {
            Err(Error::mesh_record(
                element.clone(),
                format!("is {component}, outside the range {range}"),
            ))
        }
    };

    match (property, value.components()) {
        (SlotProperty::AlphaMode, Components::String(components)) => {
            material.alpha_mode = match components[0].as_str() {
                "BLEND" => MeshAlphaMode::Blend,

                "MASK" => MeshAlphaMode::Mask,

                "OPAQUE" => MeshAlphaMode::Opaque,

                token => {
                    return Err(Error::mesh_record(
                        element.clone(),
                        format!("is \"{token}\", and `{name}` takes OPAQUE, MASK, or BLEND"),
                    ));
                }
            };
        }

        (SlotProperty::BaseColorFactor, Components::F64(components)) => {
            let [red, green, blue, alpha] =
                [0, 1, 2, 3].map(|index| in_range("color", components[index]));

            material.base_color_factor = TyLinSrgbaF64::new(red?, green?, blue?, alpha?);
        }

        (SlotProperty::DoubleSided, Components::Bool(components)) => {
            material.double_sided = components[0];
        }

        (SlotProperty::EmissiveFactor, Components::F64(components)) => {
            let [red, green, blue] = [0, 1, 2].map(|index| in_range("color", components[index]));

            material.emissive_factor = TyLinSrgbF64::new(red?, green?, blue?);
        }

        (
            SlotProperty::AlphaCutoff
            | SlotProperty::EmissiveStrength
            | SlotProperty::Ior
            | SlotProperty::MetallicFactor
            | SlotProperty::NormalScale
            | SlotProperty::OcclusionStrength
            | SlotProperty::RoughnessFactor
            | SlotProperty::TransmissionFactor,
            Components::F64(components),
        ) => {
            let key = match property {
                SlotProperty::AlphaCutoff => ALPHA_CUTOFF,
                SlotProperty::EmissiveStrength => EMISSIVE_STRENGTH,
                SlotProperty::Ior => IOR,
                SlotProperty::MetallicFactor => METALLIC,
                SlotProperty::NormalScale => NORMAL_SCALE,
                SlotProperty::OcclusionStrength => OCCLUSION_STRENGTH,
                SlotProperty::RoughnessFactor => ROUGHNESS,
                _ => TRANSMISSION,
            };

            let scalar = in_range(key, components[0])?;

            assert!(
                material.set_scalar(key, scalar),
                "every scalar factor has a modeled field"
            );
        }

        (
            SlotProperty::BaseColorTexture
            | SlotProperty::EmissiveTexture
            | SlotProperty::MetallicRoughnessTexture
            | SlotProperty::NormalTexture
            | SlotProperty::OcclusionTexture
            | SlotProperty::TransmissionTexture,
            _,
        ) => unreachable!("a texture slot embeds or references an image"),

        _ => return Err(wrong_shape()),
    }

    Ok(())
}
