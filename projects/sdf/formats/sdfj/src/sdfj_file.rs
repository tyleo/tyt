use crate::SdfjMain;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// The root of an SDF Json document.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct SdfjFile {
    /// The format version. A reader takes only
    /// [`SDFJ_VERSION`](crate::SDFJ_VERSION).
    pub version: u32,

    /// The document body.
    pub main: SdfjMain,
}

#[cfg(all(test, feature = "serde"))]
mod tests {
    use crate::{
        SdfjFile, SdfjMapEntry, SdfjMaterial, SdfjPropertyValue, SdfjStep, SdfjStepMaterial,
        SdfjValue,
    };
    use serde_json::{Value, json};

    /// The legs and seat of a chair.
    fn chair() -> Value {
        json!({
            "version": 1,
            "main": {
                "runtimeState": {
                    "shapes3d": [
                        {
                            "kind": "lathe",
                            "points": [[0.0375, 0], [0.03, 0.15], [0.045, 0.225], [0.03, 0.425]],
                            "axis": "y",
                            "center": [0, 0, 0],
                        },
                        { "kind": "translate", "shape": 0, "offset": [0.2, 0, 0.2] },
                        { "kind": "mirror", "shape": 1, "axes": "xz", "center": [0, 0, 0] },
                        {
                            "kind": "box",
                            "min": [-0.25, 0.425, -0.25],
                            "max": [0.25, 0.475, 0.25],
                            "round": 0,
                        },
                    ],
                    "shapes2d": [],
                    "fonts": [],
                    "materials": [
                        {
                            "kind": "material",
                            "properties": {
                                "baseColor": { "kind": "text", "value": "#8A5A2B" },
                                "roughness": { "kind": "float", "value": 0.8 },
                            },
                        },
                        { "kind": "shade", "shades": 0, "index": 0 },
                        { "kind": "shade", "shades": 0, "index": 1 },
                        { "kind": "shade", "shades": 0, "index": 2 },
                    ],
                    "shades": [{ "base": 0, "count": 3, "spread": 0.05 }],
                    "patterns": [
                        {
                            "kind": "grain",
                            "materials": [1, 2, 3],
                            "axis": "y",
                            "period": 0.05,
                            "warp": 0.0375,
                            "seed": 1,
                        },
                    ],
                    "steps": [
                        {
                            "kind": "add",
                            "name": "legs",
                            "shape": 2,
                            "material": { "kind": "pattern", "pattern": 0 },
                        },
                        {
                            "kind": "add",
                            "name": "seat",
                            "shape": 3,
                            "material": { "kind": "material", "material": 0 },
                        },
                    ],
                    "objects": [{ "name": "chair", "steps": [0, 1] }],
                    "nodes": [
                        {
                            "name": "chair",
                            "pivot": [0, 0, 0],
                            "offset": [0, 0, 0],
                            "rotation": [],
                            "joint": false,
                            "childObjects": [0],
                            "childNodes": [],
                        },
                    ],
                    "rootNodes": [0],
                    "names": {
                        "shapes3d": { "leg": 0 },
                        "shapes2d": {},
                        "materials": { "walnut": 0, "wood": 0 },
                        "patterns": {},
                        "steps": { "legs": 0 },
                        "parts": { "chair": 0 },
                    },
                },
            },
        })
    }

    /// The chair with `edit` applied to its tables.
    fn chair_with(edit: impl FnOnce(&mut Value)) -> Value {
        let mut chair = chair();

        edit(&mut chair["main"]["runtimeState"]);

        chair
    }

    /// The first material's properties after reading `properties`.
    fn properties(properties: Value) -> Vec<SdfjPropertyValue> {
        let chair = chair_with(|state| state["materials"][0]["properties"] = properties);

        let file: SdfjFile = serde_json::from_value(chair).unwrap();

        let SdfjMaterial::Material { properties } = file.main.runtime_state.materials[0].clone()
        else {
            panic!("the first material holds properties");
        };

        properties
            .into_entries()
            .into_iter()
            .map(|entry| entry.value)
            .collect()
    }

    #[test]
    fn a_document_round_trips() {
        let file: SdfjFile = serde_json::from_value(chair()).unwrap();

        let text = serde_json::to_string(&file).unwrap();

        assert_eq!(serde_json::from_str::<SdfjFile>(&text).unwrap(), file);

        let state = &file.main.runtime_state;

        assert_eq!(
            state.steps[0],
            SdfjStep::Add {
                name: "legs".to_owned(),
                shape: 2,
                material: SdfjStepMaterial::Pattern { pattern: 0 },
            }
        );

        assert_eq!(
            state.names.materials.entries(),
            [
                SdfjMapEntry {
                    key: "walnut".to_owned(),
                    value: 0,
                },
                SdfjMapEntry {
                    key: "wood".to_owned(),
                    value: 0,
                },
            ]
        );
    }

    #[test]
    fn a_write_holds_each_empty_table_and_names_map() {
        let file: SdfjFile = serde_json::from_value(chair()).unwrap();

        let value = serde_json::to_value(&file).unwrap();

        let state = &value["main"]["runtimeState"];

        assert_eq!(state["shapes2d"], json!([]));

        assert_eq!(state["names"]["patterns"], json!({}));

        assert_eq!(state["nodes"][0]["rotation"], json!([]));

        assert_eq!(state["nodes"][0]["joint"], json!(false));
    }

    #[test]
    fn an_unknown_key_fails_to_read() {
        let documents = [
            chair_with(|state| state["extra"] = json!([])),
            chair_with(|state| state["shapes3d"][3]["extra"] = json!([0, 0, 0])),
            chair_with(|state| state["nodes"][0]["extra"] = json!(1)),
            chair_with(|state| state["shades"][0]["extra"] = json!(1)),
            chair_with(|state| state["steps"][1]["material"]["pattern"] = json!(0)),
            chair_with(|state| state["names"]["nodes"] = json!({})),
        ];

        for document in documents {
            assert!(serde_json::from_value::<SdfjFile>(document).is_err());
        }

        let mut chair = chair();

        chair["main"]["editState"] = json!({});

        assert!(serde_json::from_value::<SdfjFile>(chair).is_err());
    }

    #[test]
    fn a_missing_key_fails_to_read() {
        let without = |pointer: &str, key: &str| {
            let mut chair = chair();

            let removed = chair
                .pointer_mut(pointer)
                .unwrap()
                .as_object_mut()
                .unwrap()
                .remove(key);

            assert!(removed.is_some(), "{pointer} holds {key}");

            chair
        };

        let documents = [
            without("", "version"),
            without("", "main"),
            without("/main", "runtimeState"),
            without("/main/runtimeState", "shapes2d"),
            without("/main/runtimeState", "fonts"),
            without("/main/runtimeState", "rootNodes"),
            without("/main/runtimeState", "names"),
            without("/main/runtimeState/names", "parts"),
            without("/main/runtimeState/shapes3d/0", "axis"),
            without("/main/runtimeState/shapes3d/3", "round"),
            without("/main/runtimeState/shades/0", "spread"),
            without("/main/runtimeState/patterns/0", "warp"),
            without("/main/runtimeState/steps/0", "material"),
            without("/main/runtimeState/nodes/0", "pivot"),
            without("/main/runtimeState/nodes/0", "rotation"),
            without("/main/runtimeState/nodes/0", "joint"),
        ];

        for document in documents {
            assert!(serde_json::from_value::<SdfjFile>(document).is_err());
        }
    }

    #[test]
    fn an_unknown_kind_fails_to_read() {
        let documents = [
            chair_with(|state| state["shapes3d"][3]["kind"] = json!("cube")),
            chair_with(|state| state["steps"][0]["material"]["kind"] = json!("shade")),
        ];

        for document in documents {
            assert!(serde_json::from_value::<SdfjFile>(document).is_err());
        }
    }

    #[test]
    fn an_explicit_null_fails_to_read() {
        let documents = [
            chair_with(|state| state["shapes3d"][3]["round"] = Value::Null),
            chair_with(|state| state["nodes"][0]["pivot"] = Value::Null),
            chair_with(|state| state["steps"][0]["material"] = Value::Null),
            chair_with(|state| state["fonts"] = Value::Null),
        ];

        for document in documents {
            assert!(serde_json::from_value::<SdfjFile>(document).is_err());
        }
    }

    #[test]
    fn an_index_reads_only_as_a_whole_number() {
        let documents = [
            chair_with(|state| state["steps"][0]["shape"] = json!(2.0)),
            chair_with(|state| state["rootNodes"] = json!([-1])),
            chair_with(|state| state["names"]["steps"]["legs"] = json!("0")),
        ];

        for document in documents {
            assert!(serde_json::from_value::<SdfjFile>(document).is_err());
        }
    }

    #[test]
    fn a_count_a_seed_and_an_int_read_only_as_whole_numbers() {
        let documents = [
            chair_with(|state| state["shades"][0]["count"] = json!(3.5)),
            chair_with(|state| state["shades"][0]["count"] = json!(0)),
            chair_with(|state| state["patterns"][0]["seed"] = json!(1.5)),
            chair_with(|state| state["patterns"][0]["seed"] = json!(2_i64.pow(31))),
            chair_with(|state| {
                state["materials"][0]["properties"]["p"] = json!({ "kind": "int", "value": 3.5 })
            }),
        ];

        for document in documents {
            assert!(serde_json::from_value::<SdfjFile>(document).is_err());
        }
    }

    #[test]
    fn each_property_kind_reads_as_its_value() {
        let values = properties(json!({
            "bool": { "kind": "bool", "value": true },
            "float": { "kind": "float", "value": 0.5 },
            "floats": { "kind": "float-array", "value": [0.5, 1] },
            "int": { "kind": "int", "value": 3 },
            "ints": { "kind": "int-array", "value": [1, 2] },
            "json": { "kind": "json", "value": { "k": null } },
            "text": { "kind": "text", "value": "#FFFFFF" },
        }));

        assert_eq!(
            values,
            [
                SdfjPropertyValue::Bool(true),
                SdfjPropertyValue::Float(0.5),
                SdfjPropertyValue::FloatArray(vec![0.5, 1.0]),
                SdfjPropertyValue::Int(3),
                SdfjPropertyValue::IntArray(vec![1, 2]),
                SdfjPropertyValue::Json(
                    serde_json::from_value::<SdfjValue>(json!({ "k": null })).unwrap()
                ),
                SdfjPropertyValue::Text("#FFFFFF".to_owned()),
            ]
        );
    }

    #[test]
    fn a_malformed_property_value_fails_to_read() {
        let documents = [
            json!({ "p": 0.5 }),
            json!({ "p": { "kind": "decimal", "value": 3 } }),
            json!({ "p": { "kind": "int", "value": "3" } }),
            json!({ "p": { "kind": "int", "value": [1, 2] } }),
            json!({ "p": { "kind": "int-array", "value": 3 } }),
            json!({ "p": { "kind": "int", "value": 3, "extra": 1 } }),
            json!({ "p": null }),
        ];

        for document in documents {
            let chair = chair_with(|state| state["materials"][0]["properties"] = document);

            assert!(serde_json::from_value::<SdfjFile>(chair).is_err());
        }
    }
}
