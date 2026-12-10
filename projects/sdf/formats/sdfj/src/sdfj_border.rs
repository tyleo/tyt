#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// What a `bricks` or `cells` pattern fills between its pieces: the `border`
/// of an [`SdfjPattern`](crate::SdfjPattern).
#[derive(Clone, Copy, Debug, PartialEq)]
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
pub enum SdfjBorder {
    /// No seam.
    // The braces make serde reject any key beside `kind`.
    None {},

    /// A seam `width` wide of the material at this index into
    /// [`SdfjRuntimeState::materials`](crate::SdfjRuntimeState::materials).
    Seam {
        material: usize,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        width: f64,
    },
}

#[cfg(all(test, feature = "serde"))]
mod tests {
    use crate::SdfjBorder;
    use serde_json::json;

    #[test]
    fn each_form_round_trips_and_rejects_another_form_s_keys() {
        for (value, json) in [
            (SdfjBorder::None {}, json!({ "kind": "none" })),
            (
                SdfjBorder::Seam {
                    material: 1,
                    width: 0.02,
                },
                json!({ "kind": "seam", "material": 1, "width": 0.02 }),
            ),
        ] {
            assert_eq!(serde_json::to_value(value).unwrap(), json);

            assert_eq!(serde_json::from_value::<SdfjBorder>(json).unwrap(), value);
        }

        for json in [
            json!({ "kind": "none", "material": 1, "width": 0.02 }),
            json!({ "kind": "seam", "material": 1 }),
            json!({ "material": 1, "width": 0.02 }),
        ] {
            assert!(serde_json::from_value::<SdfjBorder>(json).is_err());
        }
    }
}
