#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// How a `rect` shapes its corners: the `corners` of an
/// [`SdfjShape2d::Rect`](crate::SdfjShape2d::Rect).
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
pub enum SdfjRectCorners {
    /// Corners cut by a straight edge that ends `leg` from each.
    Chamfer {
        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        leg: f64,
    },

    /// Corners rounded by `radius`. A radius of 0 keeps them square.
    Round {
        #[cfg_attr(feature = "serde", serde(serialize_with = "crate::finite"))]
        radius: f64,
    },
}

#[cfg(all(test, feature = "serde"))]
mod tests {
    use crate::SdfjRectCorners;
    use serde_json::json;

    #[test]
    fn each_form_round_trips_and_rejects_another_form_s_keys() {
        for (value, json) in [
            (
                SdfjRectCorners::Chamfer { leg: 0.1 },
                json!({ "kind": "chamfer", "leg": 0.1 }),
            ),
            (
                SdfjRectCorners::Round { radius: 0.0 },
                json!({ "kind": "round", "radius": 0.0 }),
            ),
        ] {
            assert_eq!(serde_json::to_value(value).unwrap(), json);

            assert_eq!(
                serde_json::from_value::<SdfjRectCorners>(json).unwrap(),
                value
            );
        }

        for json in [
            json!({ "kind": "chamfer", "radius": 0.1 }),
            json!({ "kind": "round", "radius": 0, "leg": 0.1 }),
            json!({ "radius": 0 }),
        ] {
            assert!(serde_json::from_value::<SdfjRectCorners>(json).is_err());
        }
    }
}
