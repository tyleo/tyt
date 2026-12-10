#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// The bound of a `coat`: the `within` of an [`SdfjStep`](crate::SdfjStep).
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
pub enum SdfjStepWithin {
    /// No bound.
    // The braces make serde reject any key beside `kind`.
    Anywhere {},

    /// The cells of the shape at this index into
    /// [`SdfjRuntimeState::shapes3d`](crate::SdfjRuntimeState::shapes3d).
    Shape { shape: usize },
}

#[cfg(all(test, feature = "serde"))]
mod tests {
    use crate::SdfjStepWithin;
    use serde_json::json;

    #[test]
    fn each_form_round_trips_and_rejects_another_form_s_keys() {
        for (value, json) in [
            (SdfjStepWithin::Anywhere {}, json!({ "kind": "anywhere" })),
            (
                SdfjStepWithin::Shape { shape: 3 },
                json!({ "kind": "shape", "shape": 3 }),
            ),
        ] {
            assert_eq!(serde_json::to_value(value).unwrap(), json);

            assert_eq!(
                serde_json::from_value::<SdfjStepWithin>(json).unwrap(),
                value
            );
        }

        for json in [
            json!({ "kind": "anywhere", "shape": 3 }),
            json!({ "kind": "shape" }),
            json!({ "shape": 3 }),
            json!(3),
        ] {
            assert!(serde_json::from_value::<SdfjStepWithin>(json).is_err());
        }
    }
}
