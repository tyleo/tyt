use crate::VoxjMain;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// The root of a Voxel Json document.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct VoxjFile {
    /// Format version.
    pub version: u32,

    /// The document body.
    pub main: VoxjMain,
}

impl VoxjFile {
    /// The only document version this crate understands.
    pub const VERSION: u32 = 1;
}

#[cfg(all(test, feature = "serde"))]
mod tests {
    use crate::{
        VoxjClip, VoxjFile, VoxjFlipbookTrack, VoxjHierarchyNode, VoxjInterpolation, VoxjMain,
        VoxjMap, VoxjMapEntry, VoxjObject, VoxjPalette, VoxjPaletteTrack, VoxjPaletteTrackValue,
        VoxjPositionBlock, VoxjProperty, VoxjRigidTrack, VoxjRuntimeState, VoxjSampleBlock,
        VoxjTransform, VoxjValue, VoxjValuePool,
    };
    use serde_json::{Value, json};

    /// Covers the full palette surface: two palettes sharing a value pool, and
    /// one channel per layer. A clip holds one track of each kind. `ext` holds
    /// a null, which is a legal value inside the namespace even though a null
    /// `ext` itself rejects.
    fn document() -> VoxjFile {
        VoxjFile {
            version: 1,
            main: VoxjMain {
                runtime_state: VoxjRuntimeState {
                    value_pools: vec![
                        VoxjValuePool::Float(vec![1.0, 2.5]),
                        VoxjValuePool::Vec4Float(vec![[1.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.0, 1.0]]),
                    ],
                    palettes: vec![
                        VoxjPalette {
                            properties: vec![VoxjProperty {
                                name: "baseColor".to_owned(),
                                value_pool: 1,
                            }],
                            materials: vec![vec![0], vec![1]],
                        },
                        VoxjPalette {
                            properties: vec![VoxjProperty {
                                name: "emissiveStrength".to_owned(),
                                value_pool: 0,
                            }],
                            materials: vec![vec![1]],
                        },
                    ],
                    objects: vec![VoxjObject {
                        name: "o".to_owned(),
                        bounds: [2, 1, 1],
                        origin: [0, 0, 0],
                        voxel_positions: VoxjPositionBlock::RawJson(vec![[0, 0, 0], [1, 0, 0]]),
                        layers: vec![0, 1],
                        voxel_samples: VoxjSampleBlock::RawJson(vec![vec![0, 1], vec![0, 0]]),
                    }],
                    nodes: vec![
                        VoxjHierarchyNode::Node {
                            name: "o".to_owned(),
                            transform: VoxjTransform {
                                position: [0.0; 3],
                                rotation: [0.0, 0.0, 0.0, 1.0],
                                scale: [1.0; 3],
                            },
                            child_nodes: Vec::new(),
                            child_objects: vec![0],
                        },
                        VoxjHierarchyNode::Flipbook {
                            name: "f".to_owned(),
                            transform: VoxjTransform {
                                position: [0.0; 3],
                                rotation: [0.0, 0.0, 0.0, 1.0],
                                scale: [1.0; 3],
                            },
                            rest_frame: 0,
                            frames: vec![0],
                        },
                    ],
                    root_nodes: vec![0],
                    animations: vec![VoxjClip {
                        name: "c".to_owned(),
                        rigid_tracks: vec![VoxjRigidTrack::Rotation {
                            node: 0,
                            interpolation: VoxjInterpolation::Linear,
                            times: vec![0.0, 0.5],
                            values: vec![[0.0, 0.0, 0.0, 1.0], [0.0, 0.0, 1.0, 0.0]],
                        }],
                        flipbook_tracks: vec![VoxjFlipbookTrack {
                            node: 1,
                            times: vec![0.0],
                            frames: vec![0],
                        }],
                        palette_tracks: vec![VoxjPaletteTrack {
                            palette: 1,
                            material: 0,
                            property: 0,
                            interpolation: VoxjInterpolation::CubicSpline,
                            times: vec![0.0],
                            values: vec![
                                VoxjPaletteTrackValue::Int(0),
                                VoxjPaletteTrackValue::Float(2.5),
                                VoxjPaletteTrackValue::Int(0),
                            ],
                        }],
                    }],
                },
                edit_state: None,
                ext: Some(VoxjMap::new(vec![VoxjMapEntry {
                    key: "vendor".to_owned(),
                    value: VoxjValue::Null,
                }])),
            },
        }
    }

    /// The wire form of [`document`], spelling out every renamed field.
    fn wire_document() -> Value {
        json!({
            "version": 1,
            "main": {
                "runtimeState": {
                    "valuePools": [
                        { "kind": "float", "values": [1, 2.5] },
                        {
                            "kind": "vec-4-float",
                            "values": [[1, 0, 0, 1], [0, 1, 0, 1]],
                        },
                    ],
                    "palettes": [
                        {
                            "properties": [
                                { "name": "baseColor", "valuePool": 1 },
                            ],
                            "materials": [[0], [1]],
                        },
                        {
                            "properties": [
                                { "name": "emissiveStrength", "valuePool": 0 },
                            ],
                            "materials": [[1]],
                        },
                    ],
                    "objects": [
                        {
                            "name": "o",
                            "bounds": [2, 1, 1],
                            "origin": [0, 0, 0],
                            "voxelPositions": {
                                "encoding": "raw-json",
                                "data": [[0, 0, 0], [1, 0, 0]],
                            },
                            "layers": [0, 1],
                            "voxelSamples": {
                                "encoding": "raw-json",
                                "data": [[0, 1], [0, 0]],
                            },
                        },
                    ],
                    "nodes": [
                        {
                            "kind": "node",
                            "name": "o",
                            "transform": {
                                "position": [0.0, 0.0, 0.0],
                                "rotation": [0.0, 0.0, 0.0, 1.0],
                                "scale": [1.0, 1.0, 1.0],
                            },
                            "childNodes": [],
                            "childObjects": [0],
                        },
                        {
                            "kind": "flipbook",
                            "name": "f",
                            "transform": {
                                "position": [0.0, 0.0, 0.0],
                                "rotation": [0.0, 0.0, 0.0, 1.0],
                                "scale": [1.0, 1.0, 1.0],
                            },
                            "restFrame": 0,
                            "frames": [0],
                        },
                    ],
                    "rootNodes": [0],
                    "animations": [
                        {
                            "name": "c",
                            "rigidTracks": [
                                {
                                    "node": 0,
                                    "path": "rotation",
                                    "interpolation": "LINEAR",
                                    "times": [0.0, 0.5],
                                    "values": [[0.0, 0.0, 0.0, 1.0], [0.0, 0.0, 1.0, 0.0]],
                                },
                            ],
                            "flipbookTracks": [{ "node": 1, "times": [0.0], "frames": [0] }],
                            "paletteTracks": [
                                {
                                    "palette": 1,
                                    "material": 0,
                                    "property": 0,
                                    "interpolation": "CUBICSPLINE",
                                    "times": [0.0],
                                    "values": [0, 2.5, 0],
                                },
                            ],
                        },
                    ],
                },
                "ext": { "vendor": null },
            },
        })
    }

    #[test]
    fn round_trips_the_wire_shape() {
        let file = document();
        let wire = serde_json::to_value(&file).unwrap();
        assert_eq!(wire, wire_document());
        assert_eq!(serde_json::from_value::<VoxjFile>(wire).unwrap(), file);
    }

    #[test]
    fn null_optional_fields_reject() {
        for key in ["editState", "ext"] {
            let mut wire = wire_document();
            wire.pointer_mut("/main")
                .unwrap()
                .as_object_mut()
                .unwrap()
                .insert(key.to_owned(), Value::Null);
            assert!(serde_json::from_value::<VoxjFile>(wire).is_err());
        }
    }

    #[test]
    fn a_node_without_its_kind_rejects() {
        let mut wire = wire_document();
        wire.pointer_mut("/main/runtimeState/nodes/0")
            .unwrap()
            .as_object_mut()
            .unwrap()
            .remove("kind");
        assert!(serde_json::from_value::<VoxjFile>(wire).is_err());
    }

    #[test]
    fn a_flipbook_with_children_rejects() {
        let mut wire = wire_document();
        wire.pointer_mut("/main/runtimeState/nodes/1")
            .unwrap()
            .as_object_mut()
            .unwrap()
            .insert("childNodes".to_owned(), json!([]));
        assert!(serde_json::from_value::<VoxjFile>(wire).is_err());
    }

    #[test]
    fn a_document_without_animations_rejects() {
        let mut wire = wire_document();
        wire.pointer_mut("/main/runtimeState")
            .unwrap()
            .as_object_mut()
            .unwrap()
            .remove("animations");
        assert!(serde_json::from_value::<VoxjFile>(wire).is_err());
    }

    #[test]
    fn a_clip_without_a_track_list_rejects() {
        for key in ["rigidTracks", "flipbookTracks", "paletteTracks"] {
            let mut wire = wire_document();
            wire.pointer_mut("/main/runtimeState/animations/0")
                .unwrap()
                .as_object_mut()
                .unwrap()
                .remove(key);
            assert!(serde_json::from_value::<VoxjFile>(wire).is_err());
        }
    }

    #[test]
    fn a_rigid_track_takes_only_known_paths() {
        let mut wire = wire_document();
        *wire
            .pointer_mut("/main/runtimeState/animations/0/rigidTracks/0/path")
            .unwrap() = json!("weights");
        assert!(serde_json::from_value::<VoxjFile>(wire).is_err());
    }

    #[test]
    fn a_track_with_an_unknown_key_rejects() {
        for track in ["rigidTracks", "flipbookTracks", "paletteTracks"] {
            let mut wire = wire_document();
            wire.pointer_mut(&format!("/main/runtimeState/animations/0/{track}/0"))
                .unwrap()
                .as_object_mut()
                .unwrap()
                .insert("weights".to_owned(), json!([]));
            assert!(serde_json::from_value::<VoxjFile>(wire).is_err(), "{track}");
        }
    }

    #[test]
    fn a_rotation_key_holds_four_components() {
        let mut wire = wire_document();
        *wire
            .pointer_mut("/main/runtimeState/animations/0/rigidTracks/0/values/0")
            .unwrap() = json!([0.0, 0.0, 0.0]);
        assert!(serde_json::from_value::<VoxjFile>(wire).is_err());
    }

    #[test]
    fn a_non_finite_track_number_errors_on_write() {
        let mut file = document();
        file.main.runtime_state.animations[0].flipbook_tracks[0].times[0] = f64::NAN;
        assert!(serde_json::to_value(&file).is_err());

        let mut file = document();
        let VoxjRigidTrack::Rotation { values, .. } =
            &mut file.main.runtime_state.animations[0].rigid_tracks[0]
        else {
            unreachable!("the document's rigid track turns");
        };
        values[0][3] = f64::INFINITY;
        assert!(serde_json::to_value(&file).is_err());
    }
}
