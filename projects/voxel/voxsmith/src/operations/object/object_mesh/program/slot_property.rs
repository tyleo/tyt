use crate::operations::object::Transfer;

/// A modeled material field a slot write fills, under the property names of
/// the document's material model.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SlotProperty {
    AlphaCutoff,

    AlphaMode,

    BaseColorFactor,

    BaseColorTexture,

    DoubleSided,

    EmissiveFactor,

    EmissiveStrength,

    EmissiveTexture,

    Ior,

    MetallicFactor,

    MetallicRoughnessTexture,

    NormalScale,

    NormalTexture,

    OcclusionStrength,

    OcclusionTexture,

    RoughnessFactor,

    TransmissionFactor,

    TransmissionTexture,
}

impl SlotProperty {
    /// The property named `name`, or `None` outside the vocabulary.
    pub(crate) fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "alphaCutoff" => SlotProperty::AlphaCutoff,
            "alphaMode" => SlotProperty::AlphaMode,
            "baseColorFactor" => SlotProperty::BaseColorFactor,
            "baseColorTexture" => SlotProperty::BaseColorTexture,
            "doubleSided" => SlotProperty::DoubleSided,
            "emissiveFactor" => SlotProperty::EmissiveFactor,
            "emissiveStrength" => SlotProperty::EmissiveStrength,
            "emissiveTexture" => SlotProperty::EmissiveTexture,
            "ior" => SlotProperty::Ior,
            "metallicFactor" => SlotProperty::MetallicFactor,
            "metallicRoughnessTexture" => SlotProperty::MetallicRoughnessTexture,
            "normalScale" => SlotProperty::NormalScale,
            "normalTexture" => SlotProperty::NormalTexture,
            "occlusionStrength" => SlotProperty::OcclusionStrength,
            "occlusionTexture" => SlotProperty::OcclusionTexture,
            "roughnessFactor" => SlotProperty::RoughnessFactor,
            "transmissionFactor" => SlotProperty::TransmissionFactor,
            "transmissionTexture" => SlotProperty::TransmissionTexture,
            _ => return None,
        })
    }

    /// Whether the property takes an image.
    pub(crate) fn is_texture(self) -> bool {
        matches!(
            self,
            SlotProperty::BaseColorTexture
                | SlotProperty::EmissiveTexture
                | SlotProperty::MetallicRoughnessTexture
                | SlotProperty::NormalTexture
                | SlotProperty::OcclusionTexture
                | SlotProperty::TransmissionTexture
        )
    }

    /// The encoding a texture property fixes for its image.
    pub(crate) fn transfer(self) -> Transfer {
        match self {
            SlotProperty::BaseColorTexture | SlotProperty::EmissiveTexture => Transfer::Srgb,

            SlotProperty::MetallicRoughnessTexture
            | SlotProperty::NormalTexture
            | SlotProperty::OcclusionTexture
            | SlotProperty::TransmissionTexture => Transfer::Linear,

            _ => unreachable!("a factor fixes no image encoding"),
        }
    }
}
