#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// What a `spline` makes of its curve: the `curve` of an
/// [`SdfjShape2d::Spline`](crate::SdfjShape2d::Spline).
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
pub enum SdfjSplineCurve {
    /// An outline closed back to the first point.
    // The braces make serde reject any key beside `kind`.
    Closed {},

    /// An open line `width` across.
    Open {
        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        width: f64,
    },
}

#[cfg(all(test, feature = "serde"))]
mod tests {
    use crate::SdfjSplineCurve;
    use serde_json::json;

    #[test]
    fn each_form_round_trips_and_rejects_another_form_s_keys() {
        for (value, json) in [
            (SdfjSplineCurve::Closed {}, json!({ "kind": "closed" })),
            (
                SdfjSplineCurve::Open { width: 0.1 },
                json!({ "kind": "open", "width": 0.1 }),
            ),
        ] {
            assert_eq!(serde_json::to_value(value).unwrap(), json);

            assert_eq!(
                serde_json::from_value::<SdfjSplineCurve>(json).unwrap(),
                value
            );
        }

        for json in [
            json!({ "kind": "closed", "width": 0.1 }),
            json!({ "kind": "open" }),
            json!({ "width": 0.1 }),
            json!(0.1),
        ] {
            assert!(serde_json::from_value::<SdfjSplineCurve>(json).is_err());
        }
    }
}
