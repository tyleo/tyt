#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// What a step writes into its cells: the `material` of an
/// [`SdfjStep`](crate::SdfjStep).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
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
pub enum SdfjStepMaterial {
    /// One material in every cell: an index into
    /// [`SdfjRuntimeState::materials`](crate::SdfjRuntimeState::materials).
    Material { material: usize },

    /// A pattern picking a material per cell: an index into
    /// [`SdfjRuntimeState::patterns`](crate::SdfjRuntimeState::patterns).
    Pattern { pattern: usize },
}

#[cfg(all(test, feature = "serde"))]
mod tests {
    use crate::SdfjStepMaterial;
    use serde_json::json;

    #[test]
    fn each_form_round_trips_and_rejects_another_form_s_keys() {
        for (value, json) in [
            (
                SdfjStepMaterial::Material { material: 2 },
                json!({ "kind": "material", "material": 2 }),
            ),
            (
                SdfjStepMaterial::Pattern { pattern: 1 },
                json!({ "kind": "pattern", "pattern": 1 }),
            ),
        ] {
            assert_eq!(serde_json::to_value(value).unwrap(), json);

            assert_eq!(
                serde_json::from_value::<SdfjStepMaterial>(json).unwrap(),
                value
            );
        }

        for json in [
            json!({ "kind": "material", "pattern": 1 }),
            json!({ "kind": "material", "material": 2, "pattern": 1 }),
            json!({ "material": 2 }),
            json!(2),
        ] {
            assert!(serde_json::from_value::<SdfjStepMaterial>(json).is_err());
        }
    }
}
