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
        SdfjAxis, SdfjAxisRotation, SdfjBorder, SdfjClip, SdfjFile, SdfjFlipbookTrack,
        SdfjHierarchyNode, SdfjInterpolation, SdfjMapEntry, SdfjMaterial, SdfjPaletteTrack,
        SdfjPaletteTrackValue, SdfjPropertyValue, SdfjRigidTrack, SdfjRotationTrackValue,
        SdfjSplineCurve, SdfjStep, SdfjStepMaterial, SdfjStepOnto, SdfjStepWithin, SdfjTorusRing,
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
                                "baseColor": { "kind": "vec-4-float", "value": [0.25, 0.1, 0.025, 1] },
                                "roughness": { "kind": "float", "value": 0.8 },
                            },
                        },
                        { "kind": "shade", "shades": 0, "index": 0 },
                        { "kind": "shade", "shades": 0, "index": 1 },
                        { "kind": "shade", "shades": 0, "index": 2 },
                    ],
                    "shades": [
                        { "base": 0, "color": "baseColor", "count": 3, "spread": 0.05 }
                    ],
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
                            "kind": "node",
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
                    "animations": [],
                    "names": {
                        "shapes3d": { "leg": 0 },
                        "shapes2d": {},
                        "materials": { "walnut": 0, "wood": 0 },
                        "patterns": {},
                        "steps": { "legs": 0 },
                        "parts": { "chair": 0 },
                        "clips": {},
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

    /// The braces on an empty form make serde reject any key beside `kind`.
    #[test]
    fn an_empty_form_rejects_another_form_s_keys() {
        let border = json!({ "kind": "none", "material": 1, "width": 0.02 });
        assert!(serde_json::from_value::<SdfjBorder>(border).is_err());

        let curve = json!({ "kind": "closed", "width": 0.1 });
        assert!(serde_json::from_value::<SdfjSplineCurve>(curve).is_err());

        let onto = json!({ "kind": "all", "steps": [0] });
        assert!(serde_json::from_value::<SdfjStepOnto>(onto).is_err());

        let within = json!({ "kind": "anywhere", "shape": 3 });
        assert!(serde_json::from_value::<SdfjStepWithin>(within).is_err());

        let ring = json!({ "kind": "full", "from": 0, "to": 180 });
        assert!(serde_json::from_value::<SdfjTorusRing>(ring).is_err());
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
            without("/main/runtimeState", "animations"),
            without("/main/runtimeState", "names"),
            without("/main/runtimeState/names", "parts"),
            without("/main/runtimeState/names", "clips"),
            without("/main/runtimeState/shapes3d/0", "axis"),
            without("/main/runtimeState/shapes3d/3", "round"),
            without("/main/runtimeState/shades/0", "color"),
            without("/main/runtimeState/shades/0", "spread"),
            without("/main/runtimeState/patterns/0", "warp"),
            without("/main/runtimeState/steps/0", "material"),
            without("/main/runtimeState/nodes/0", "kind"),
            without("/main/runtimeState/nodes/0", "pivot"),
            without("/main/runtimeState/nodes/0", "rotation"),
            without("/main/runtimeState/nodes/0", "joint"),
        ];

        for document in documents {
            assert!(serde_json::from_value::<SdfjFile>(document).is_err());
        }
    }

    #[test]
    fn a_flipbook_reads_its_frames_and_rejects_a_node_s_keys() {
        let flipbook = json!({
            "kind": "flipbook",
            "name": "chair",
            "pivot": [0, 0, 0],
            "offset": [0, 0, 0],
            "rotation": [],
            "restFrame": 0,
            "frames": [0],
        });

        let file: SdfjFile =
            serde_json::from_value(chair_with(|state| state["nodes"][0] = flipbook.clone()))
                .unwrap();

        assert_eq!(
            file.main.runtime_state.nodes[0],
            SdfjHierarchyNode::Flipbook {
                name: "chair".to_owned(),
                pivot: [0.0; 3],
                offset: [0.0; 3],
                rotation: Vec::new(),
                rest_frame: 0,
                frames: vec![0],
            }
        );

        for key in ["joint", "childObjects", "childNodes"] {
            let mut node = flipbook.clone();

            node[key] = json!(false);

            let chair = chair_with(|state| state["nodes"][0] = node);

            assert!(serde_json::from_value::<SdfjFile>(chair).is_err(), "{key}");
        }
    }

    /// A clip with tracks of each kind.
    fn greet() -> Value {
        json!({
            "name": "greet",
            "rigidTracks": [
                {
                    "node": 0,
                    "path": "rotation",
                    "interpolation": "CUBICSPLINE",
                    "times": [0],
                    "values": [[0, 0, 240], [{ "axis": "z", "degrees": 60 }], [0, 0, 240]],
                },
                {
                    "node": 0,
                    "path": "offset",
                    "interpolation": "STEP",
                    "times": [0, 0.25],
                    "values": [[0, 0, 0], [0, 0.1, 0]],
                },
            ],
            "flipbookTracks": [{ "node": 0, "times": [0, 2], "frames": [0, 1] }],
            "paletteTracks": [
                {
                    "material": 0,
                    "property": "emissiveColor",
                    "interpolation": "LINEAR",
                    "times": [0, 0.5],
                    "values": ["#FF4030", "#FFD040"],
                },
            ],
        })
    }

    #[test]
    fn a_clip_reads_each_track_kind() {
        let chair = chair_with(|state| state["animations"] = json!([greet()]));

        let file: SdfjFile = serde_json::from_value(chair).unwrap();

        assert_eq!(
            file.main.runtime_state.animations,
            [SdfjClip {
                name: "greet".to_owned(),
                rigid_tracks: vec![
                    SdfjRigidTrack::Rotation {
                        node: 0,
                        interpolation: SdfjInterpolation::CubicSpline,
                        times: vec![0.0],
                        values: vec![
                            SdfjRotationTrackValue::AngularVelocity([0.0, 0.0, 240.0]),
                            SdfjRotationTrackValue::Rotation(vec![SdfjAxisRotation {
                                axis: SdfjAxis::Z,
                                degrees: 60.0,
                            }]),
                            SdfjRotationTrackValue::AngularVelocity([0.0, 0.0, 240.0]),
                        ],
                    },
                    SdfjRigidTrack::Offset {
                        node: 0,
                        interpolation: SdfjInterpolation::Step,
                        times: vec![0.0, 0.25],
                        values: vec![[0.0; 3], [0.0, 0.1, 0.0]],
                    },
                ],
                flipbook_tracks: vec![SdfjFlipbookTrack {
                    node: 0,
                    times: vec![0.0, 2.0],
                    frames: vec![0, 1],
                }],
                palette_tracks: vec![SdfjPaletteTrack {
                    material: 0,
                    property: "emissiveColor".to_owned(),
                    interpolation: SdfjInterpolation::Linear,
                    times: vec![0.0, 0.5],
                    values: vec![
                        SdfjPaletteTrackValue::Text("#FF4030".to_owned()),
                        SdfjPaletteTrackValue::Text("#FFD040".to_owned()),
                    ],
                }],
            }]
        );

        let text = serde_json::to_string(&file).unwrap();

        assert_eq!(serde_json::from_str::<SdfjFile>(&text).unwrap(), file);
    }

    #[test]
    fn a_track_rejects_an_unknown_path_or_key() {
        let edits: [fn(&mut Value); 6] = [
            |clip| clip["rigidTracks"][0]["path"] = json!("scale"),
            |clip| clip["rigidTracks"][1]["frames"] = json!([0]),
            |clip| clip["rigidTracks"][1]["interpolation"] = json!("linear"),
            |clip| clip["rigidTracks"][0]["values"][0] = json!([0, 240]),
            |clip| clip["flipbookTracks"][0]["interpolation"] = json!("STEP"),
            |clip| clip["paletteTracks"][0]["palette"] = json!(0),
        ];

        for edit in edits {
            let mut clip = greet();

            edit(&mut clip);

            let chair = chair_with(|state| state["animations"] = json!([clip]));

            assert!(serde_json::from_value::<SdfjFile>(chair).is_err());
        }
    }

    #[test]
    fn each_property_kind_reads_as_its_value() {
        let values = properties(json!({
            "bool": { "kind": "bool", "value": true },
            "float": { "kind": "float", "value": 0.5 },
            "int": { "kind": "int", "value": 3 },
            "json": { "kind": "json", "value": { "k": null } },
            "string": { "kind": "string", "value": "oak" },
            "vec2f": { "kind": "vec-2-float", "value": [0.5, 1] },
            "vec2i": { "kind": "vec-2-int", "value": [1, 2] },
            "vec3f": { "kind": "vec-3-float", "value": [0.5, 1, 0] },
            "vec3i": { "kind": "vec-3-int", "value": [1, 2, 3] },
            "vec4f": { "kind": "vec-4-float", "value": [0.5, 1, 0, 1] },
            "vec4i": { "kind": "vec-4-int", "value": [1, 2, 3, 4] },
        }));

        assert_eq!(
            values,
            [
                SdfjPropertyValue::Bool(true),
                SdfjPropertyValue::Float(0.5),
                SdfjPropertyValue::Int(3),
                SdfjPropertyValue::Json(
                    serde_json::from_value::<SdfjValue>(json!({ "k": null })).unwrap()
                ),
                SdfjPropertyValue::String("oak".to_owned()),
                SdfjPropertyValue::Vec2Float([0.5, 1.0]),
                SdfjPropertyValue::Vec2Int([1, 2]),
                SdfjPropertyValue::Vec3Float([0.5, 1.0, 0.0]),
                SdfjPropertyValue::Vec3Int([1, 2, 3]),
                SdfjPropertyValue::Vec4Float([0.5, 1.0, 0.0, 1.0]),
                SdfjPropertyValue::Vec4Int([1, 2, 3, 4]),
            ]
        );
    }
}
