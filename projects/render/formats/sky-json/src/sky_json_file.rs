use crate::SkyJsonMain;
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// The root of a Sky Json document.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(Deserialize, Serialize))]
#[cfg_attr(feature = "serde", serde(deny_unknown_fields))]
pub struct SkyJsonFile {
    /// Format version.
    pub version: u32,

    /// The document body.
    pub main: SkyJsonMain,
}

impl SkyJsonFile {
    /// The only document version this crate understands.
    pub const VERSION: u32 = 1;
}

#[cfg(all(test, feature = "serde"))]
mod tests {
    use crate::{
        SkyJsonBackground, SkyJsonCube, SkyJsonFile, SkyJsonImage, SkyJsonMain, SkyJsonNames,
        SkyJsonRuntimeState, SkyJsonSky, SkyJsonSkySprite, SkyJsonSprite,
    };
    use serde_json::json;
    use std::collections::BTreeMap;

    #[test]
    fn a_document_reads_its_tables_in_camel_case() {
        let text = json!({
            "version": 1,
            "main": {
                "runtimeState": {
                    "images": [
                        { "path": "noon/pos-x.png" },
                        { "path": "noon/sun.png" }
                    ],
                    "backgrounds": [
                        { "kind": "cube", "posX": 0, "negX": 0, "posY": 0, "negY": 0, "posZ": 0, "negZ": 0 },
                        { "kind": "equirect", "image": 0 }
                    ],
                    "sprites": [{ "image": 1, "width": 8.04 }],
                    "skies": [{
                        "background": 0,
                        "strength": 1.0,
                        "sprites": [{ "sprite": 0, "rotation": [0.0, 0.0, 0.0, 1.0] }]
                    }],
                    "names": { "skies": { "noon": 0 }, "sprites": { "sun": 0 } }
                }
            }
        });

        let file: SkyJsonFile = serde_json::from_value(text.clone()).unwrap();

        assert_eq!(
            file,
            SkyJsonFile {
                version: 1,
                main: SkyJsonMain {
                    runtime_state: SkyJsonRuntimeState {
                        images: vec![
                            SkyJsonImage {
                                path: "noon/pos-x.png".to_owned()
                            },
                            SkyJsonImage {
                                path: "noon/sun.png".to_owned()
                            },
                        ],
                        backgrounds: vec![
                            SkyJsonBackground::Cube(SkyJsonCube {
                                pos_x: 0,
                                neg_x: 0,
                                pos_y: 0,
                                neg_y: 0,
                                pos_z: 0,
                                neg_z: 0,
                            }),
                            SkyJsonBackground::Equirect { image: 0 },
                        ],
                        sprites: vec![SkyJsonSprite {
                            image: 1,
                            width: 8.04
                        }],
                        skies: vec![SkyJsonSky {
                            background: 0,
                            strength: 1.0,
                            sprites: vec![SkyJsonSkySprite {
                                sprite: 0,
                                rotation: [0.0, 0.0, 0.0, 1.0],
                            }],
                        }],
                        names: SkyJsonNames {
                            skies: BTreeMap::from([("noon".to_owned(), 0)]),
                            sprites: BTreeMap::from([("sun".to_owned(), 0)]),
                        },
                    },
                },
            }
        );

        assert_eq!(serde_json::to_value(&file).unwrap(), text);
    }

    #[test]
    fn an_unknown_key_errors() {
        let text = json!({
            "version": 1,
            "main": {
                "runtimeState": {
                    "images": [],
                    "backgrounds": [],
                    "sprites": [],
                    "skies": [],
                    "names": { "skies": {}, "sprites": {} }
                }
            }
        });
        assert!(serde_json::from_value::<SkyJsonFile>(text.clone()).is_ok());

        let mut extra = text;
        extra["main"]["editState"] = json!({});
        assert!(serde_json::from_value::<SkyJsonFile>(extra).is_err());
    }
}
