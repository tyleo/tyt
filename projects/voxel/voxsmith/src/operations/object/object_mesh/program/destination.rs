use crate::{
    Error, Result,
    operations::object::{
        AttributeWrite, CheckedDestination, ExtraForm, ExtraSource, ExtraWrite, FileForm, Landing,
        MeshElement, MeshRecord, SlotProperty, SlotSource, Transfer,
    },
};
use branded_id::IteratorExt;
use vox_value_language::{
    CheckedProgram, Dimension, Domain, Expression, Scalar, check_expression,
    check_expression_in_context, parse_expression,
};

/// A record element holding an expression the run writes somewhere.
#[derive(Clone, Debug, PartialEq)]
pub struct Destination {
    pub element: MeshElement,

    pub landing: Landing,

    pub text: String,

    pub expression: Expression,

    /// The number type a bare literal takes, or `None` when the landing fixes
    /// none.
    pub literal_context: Option<Scalar>,
}

impl Destination {
    /// Every destination `record` holds, in table order, with each expression
    /// parsed. Errors if a slot names a property the material model does not
    /// hold or fills a factor from a file, if a builtin attribute is outside
    /// the modeled vocabulary, or on an expression that fails to parse.
    pub(crate) fn of_record(record: &MeshRecord) -> Result<Vec<Self>> {
        let mut destinations = Vec::new();

        let extras = |destinations: &mut Vec<Self>,
                      extras: &[ExtraWrite],
                      element: &dyn Fn(&str) -> MeshElement|
         -> Result<()> {
            for extra in extras {
                let ExtraSource::Value(value) = &extra.source else {
                    continue;
                };

                let (landing, literal_context) = match extra.form {
                    ExtraForm::Image => (Landing::Texture, Some(Scalar::F64)),
                    ExtraForm::Json => (Landing::Json, transfer_context(value.transfer)),
                };

                destinations.push(parsed(
                    element(&extra.name),
                    landing,
                    &value.expression,
                    literal_context,
                )?);
            }

            Ok(())
        };

        for (material_id, material) in record.materials.iter().enumerate_ids() {
            for slot in &material.slots {
                let element = MeshElement::Slot {
                    material_id,
                    property: slot.property.clone(),
                };

                let Some(property) = SlotProperty::parse(&slot.property) else {
                    return Err(Error::mesh_record(
                        element,
                        "is not a material property the document models",
                    ));
                };

                let SlotSource::Value(text) = &slot.source else {
                    if !property.is_texture() {
                        return Err(Error::mesh_record(
                            element,
                            format!("references a file, and `{}` takes a value", slot.property),
                        ));
                    }

                    continue;
                };

                let landing = if property.is_texture() {
                    Landing::Texture
                } else {
                    Landing::Factor
                };

                // Every numeric slot takes f64.
                destinations.push(parsed(element, landing, text, Some(Scalar::F64))?);
            }

            extras(&mut destinations, &material.extras, &|name| {
                MeshElement::MaterialExtra {
                    material_id,
                    name: name.to_owned(),
                }
            })?;
        }

        for (primitive_id, primitive) in record.primitives.iter().enumerate_ids() {
            destinations.push(parsed(
                MeshElement::PrimitiveSelect { primitive_id },
                Landing::Select,
                &primitive.select,
                None,
            )?);

            for attribute in &primitive.attributes {
                let element = MeshElement::PrimitiveAttribute {
                    primitive_id,
                    name: attribute.name().to_owned(),
                };

                let (text, literal_context) = match attribute {
                    AttributeWrite::Builtin { attribute, .. } if attribute != "COLOR_0" => {
                        return Err(Error::mesh_record(
                            element,
                            format!(
                                "is `{attribute}`, and the modeled vocabulary holds `COLOR_0` \
                                 alone"
                            ),
                        ));
                    }

                    // `COLOR_0`, the one builtin, takes f64.
                    AttributeWrite::Builtin { expression, .. } => (expression, Some(Scalar::F64)),

                    AttributeWrite::Custom { value, .. } => {
                        (&value.expression, transfer_context(value.transfer))
                    }
                };

                destinations.push(parsed(element, Landing::Attribute, text, literal_context)?);
            }
        }

        for file in &record.files {
            let (landing, literal_context) = match file.form {
                FileForm::Json { .. } => (Landing::Json, transfer_context(file.value.transfer)),
                FileForm::Png => (Landing::Texture, Some(Scalar::F64)),
            };

            destinations.push(parsed(
                MeshElement::File {
                    file: file.file.clone(),
                },
                landing,
                &file.value.expression,
                literal_context,
            )?);
        }

        extras(&mut destinations, &record.mesh_extras, &|name| {
            MeshElement::MeshExtra {
                name: name.to_owned(),
            }
        })?;

        Ok(destinations)
    }

    /// Checks the expression in the scope at `checked`'s end, and that a select
    /// is a bool read at the faces or below. Every error rises from the
    /// element.
    pub(crate) fn check(self, checked: &CheckedProgram) -> Result<CheckedDestination> {
        let expression = match self.literal_context {
            Some(context) => check_expression_in_context(&self.expression, checked, context),
            None => check_expression(&self.expression, checked),
        }
        .map_err(|error| Error::mesh_record(self.element.clone(), error))?;

        if self.landing == Landing::Select {
            let kind = expression.to_type();

            if kind.scalar != Scalar::Bool || kind.dimension != Dimension::Vec1 {
                return Err(Error::mesh_record(
                    self.element,
                    format!("is a {kind}, and a select routes by a bool"),
                ));
            }

            if kind.domain == Domain::Corner {
                return Err(Error::mesh_record(
                    self.element,
                    "reads at the corners, and a select routes whole faces",
                ));
            }
        }

        Ok(CheckedDestination {
            destination: self,
            expression,
        })
    }
}

/// Parses `text` into the destination at `element`. A parse error rises from
/// the element.
fn parsed(
    element: MeshElement,
    landing: Landing,
    text: &str,
    literal_context: Option<Scalar>,
) -> Result<Destination> {
    let expression =
        parse_expression(text).map_err(|error| Error::mesh_record(element.clone(), error))?;

    Ok(Destination {
        element,
        landing,
        text: text.to_owned(),
        expression,
        literal_context,
    })
}

/// The number type a bare literal takes under `transfer`. `srgb` transfers
/// f64 alone. `linear` writes any number type and fixes none.
fn transfer_context(transfer: Transfer) -> Option<Scalar> {
    match transfer {
        Transfer::Linear => None,
        Transfer::Srgb => Some(Scalar::F64),
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        Error,
        operations::object::{
            Destination, MaterialRecord, MeshElement, MeshRecord, Method, PrimitiveRecord,
            SlotSource, SlotWrite, TextureShape,
        },
    };
    use branded_id::{IdVec, U32Id};

    /// A record of one material with `slots` and the implicit primitive.
    fn with_slots(slots: Vec<SlotWrite>) -> MeshRecord {
        MeshRecord {
            method: Method::Greedy,
            texture_shape: TextureShape::Pot,
            scene_scale: 1.0,
            computed_bindings: Vec::new(),
            program: String::new(),
            materials: IdVec::from_vec(vec![MaterialRecord {
                slots,
                ..Default::default()
            }]),
            primitives: IdVec::from_vec(vec![PrimitiveRecord::new(
                Some(U32Id::from_u32(0)),
                "true".to_owned(),
            )]),
            files: Vec::new(),
            mesh_extras: Vec::new(),
        }
    }

    #[test]
    fn a_slot_outside_the_material_model_errors_and_names_itself() {
        let record = with_slots(vec![SlotWrite {
            property: "subsurface".to_owned(),
            source: SlotSource::File("skin.png".to_owned()),
        }]);

        let error = Destination::of_record(&record).unwrap_err();

        assert!(
            matches!(
                &error,
                Error::MeshRecord {
                    element: MeshElement::Slot { property, .. },
                    ..
                } if property == "subsurface"
            ),
            "{error}"
        );
    }

    #[test]
    fn an_expression_that_fails_to_parse_errors_from_its_element() {
        let record = with_slots(vec![SlotWrite {
            property: "emissiveStrength".to_owned(),
            source: SlotSource::Value("0.5 +".to_owned()),
        }]);

        let error = Destination::of_record(&record).unwrap_err();

        assert!(
            matches!(
                &error,
                Error::MeshRecord {
                    element: MeshElement::Slot { property, .. },
                    ..
                } if property == "emissiveStrength"
            ),
            "{error}"
        );
    }
}
