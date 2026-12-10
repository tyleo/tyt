#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// How much of its ring a `torus` keeps: the `ring` of an
/// [`SdfjShape3d::Torus`](crate::SdfjShape3d::Torus).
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
pub enum SdfjTorusRing {
    /// The arc between two angles around the axis, in degrees.
    Arc {
        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        from: f64,

        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        to: f64,
    },

    /// The whole ring.
    // The braces make serde reject any key beside `kind`.
    Full {},
}

#[cfg(all(test, feature = "serde"))]
mod tests {
    use crate::SdfjTorusRing;
    use serde_json::json;

    #[test]
    fn each_form_round_trips_and_rejects_another_form_s_keys() {
        for (value, json) in [
            (
                SdfjTorusRing::Arc {
                    from: 0.0,
                    to: 180.0,
                },
                json!({ "kind": "arc", "from": 0.0, "to": 180.0 }),
            ),
            (SdfjTorusRing::Full {}, json!({ "kind": "full" })),
        ] {
            assert_eq!(serde_json::to_value(value).unwrap(), json);

            assert_eq!(
                serde_json::from_value::<SdfjTorusRing>(json).unwrap(),
                value
            );
        }

        for json in [
            json!({ "kind": "arc", "from": 0 }),
            json!({ "kind": "full", "from": 0, "to": 180 }),
            json!({ "from": 0, "to": 180 }),
        ] {
            assert!(serde_json::from_value::<SdfjTorusRing>(json).is_err());
        }
    }
}
