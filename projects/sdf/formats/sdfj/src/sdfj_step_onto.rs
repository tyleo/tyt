#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// The cells a `paint` or a `coat` keeps to: the `onto` of an
/// [`SdfjStep`](crate::SdfjStep).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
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
pub enum SdfjStepOnto {
    /// Every live cell.
    // The braces make serde reject any key beside `kind`.
    All {},

    /// The cells the `add` steps at these indices into
    /// [`SdfjRuntimeState::steps`](crate::SdfjRuntimeState::steps) own.
    Steps { steps: Vec<usize> },
}

#[cfg(all(test, feature = "serde"))]
mod tests {
    use crate::SdfjStepOnto;
    use serde_json::json;

    #[test]
    fn each_form_round_trips_and_rejects_another_form_s_keys() {
        for (value, json) in [
            (SdfjStepOnto::All {}, json!({ "kind": "all" })),
            (
                SdfjStepOnto::Steps { steps: vec![0, 2] },
                json!({ "kind": "steps", "steps": [0, 2] }),
            ),
        ] {
            assert_eq!(serde_json::to_value(&value).unwrap(), json);

            assert_eq!(serde_json::from_value::<SdfjStepOnto>(json).unwrap(), value);
        }

        for json in [
            json!({ "kind": "all", "steps": [0] }),
            json!({ "kind": "steps" }),
            json!({ "steps": [0] }),
            json!([0]),
        ] {
            assert!(serde_json::from_value::<SdfjStepOnto>(json).is_err());
        }
    }
}
