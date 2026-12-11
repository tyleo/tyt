use crate::{
    MVoxCamera, MVoxColor, MVoxDict, MVoxFile, MVoxFrame, MVoxGroupNode, MVoxLayer, MVoxMaterial,
    MVoxMaterialType, MVoxModel, MVoxNodeAttributes, MVoxPalette, MVoxRenderObject, MVoxRotation,
    MVoxSceneNode, MVoxSceneNodeBody, MVoxShapeModel, MVoxShapeNode, MVoxTransformNode,
    MVoxUnknownChunk, MVoxVoxel,
};
use std::array;

/// A file exercising every modeled chunk: two models, a custom palette, a
/// transform -> group -> shape chain with non-default frames, a material,
/// layers, a render object, a camera, palette notes, an index map, `extra`
/// dictionaries, and an unknown chunk. The reserved color 0 is left
/// transparent so the file is also byte-stable.
pub fn sample_file() -> MVoxFile {
    let mut colors = MVoxPalette::default().colors;
    colors[1] = MVoxColor::new(10, 20, 30, 40);
    colors[255] = MVoxColor::new(1, 2, 3, 4);

    MVoxFile {
        version: 150,
        models: vec![
            MVoxModel {
                size: [2, 1, 1],
                voxels: vec![
                    MVoxVoxel {
                        x: 0,
                        y: 0,
                        z: 0,
                        color_index: 1,
                    },
                    MVoxVoxel {
                        x: 1,
                        y: 0,
                        z: 0,
                        color_index: 255,
                    },
                ],
            },
            MVoxModel {
                size: [1, 1, 1],
                voxels: vec![MVoxVoxel {
                    x: 0,
                    y: 0,
                    z: 0,
                    color_index: 2,
                }],
            },
        ],
        palette: Some(MVoxPalette { colors }),
        scene_nodes: vec![
            MVoxSceneNode {
                id: 0,
                attributes: MVoxNodeAttributes {
                    name: Some("root".to_owned()),
                    hidden: Some(false),
                    extra: MVoxDict(vec![pair("_meta", "x")]),
                },
                body: MVoxSceneNodeBody::Transform(MVoxTransformNode {
                    child: 1,
                    layer: -1,
                    frames: vec![
                        MVoxFrame {
                            rotation: MVoxRotation(105),
                            translation: [1, -2, 3],
                            frame_index: Some(0),
                            extra: MVoxDict(vec![pair("_custom", "1")]),
                        },
                        MVoxFrame::default(),
                    ],
                }),
            },
            MVoxSceneNode {
                id: 1,
                attributes: MVoxNodeAttributes::default(),
                body: MVoxSceneNodeBody::Group(MVoxGroupNode { children: vec![2] }),
            },
            MVoxSceneNode {
                id: 2,
                attributes: MVoxNodeAttributes {
                    name: Some("shape".to_owned()),
                    hidden: Some(true),
                    extra: MVoxDict::default(),
                },
                body: MVoxSceneNodeBody::Shape(MVoxShapeNode {
                    models: vec![MVoxShapeModel {
                        model: 0,
                        frame_index: Some(0),
                        extra: MVoxDict(vec![pair("_x", "y")]),
                    }],
                }),
            },
        ],
        materials: vec![MVoxMaterial {
            id: 1,
            material_type: Some(MVoxMaterialType::Glass),
            weight: Some(0.5),
            rough: Some(0.1),
            spec: None,
            ior: Some(1.5),
            att: None,
            flux: None,
            extra: MVoxDict(vec![pair("_g", "0.8")]),
        }],
        layers: vec![
            MVoxLayer {
                id: 0,
                name: Some("Layer 0".to_owned()),
                hidden: None,
                extra: MVoxDict::default(),
            },
            MVoxLayer {
                id: 1,
                name: None,
                hidden: Some(true),
                extra: MVoxDict(vec![pair("_color", "255 0 0")]),
            },
        ],
        render_objects: vec![MVoxRenderObject {
            attributes: MVoxDict(vec![pair("_type", "_ground"), pair("_color", "1 1 1")]),
        }],
        cameras: vec![MVoxCamera {
            id: 0,
            mode: Some("pers".to_owned()),
            focus: Some([1.0, 2.5, -3.0]),
            angle: Some([0.0, 0.0, 0.0]),
            radius: Some(8),
            frustum: Some(0.25),
            fov: Some(45),
            extra: MVoxDict(vec![pair("_aperture", "0")]),
        }],
        palette_notes: vec!["red".to_owned(), "green".to_owned()],
        index_map: Some(array::from_fn(|i| i as u8)),
        unknown_chunks: vec![MVoxUnknownChunk {
            id: *b"MATT",
            content: vec![1, 2, 3, 4],
            children: Vec::new(),
        }],
    }
}

/// A string pair, for `extra` dictionaries.
fn pair(key: &str, value: &str) -> (String, String) {
    (key.to_owned(), value.to_owned())
}
