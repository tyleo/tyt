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
    pub const VERSION: u32 = 2;
}

#[cfg(all(test, feature = "serde"))]
mod tests {
    use crate::{
        SkyColor, SkyJsonBackground, SkyJsonCube, SkyJsonFile, SkyJsonMain, SkyJsonRuntimeState,
        SkyJsonSky, SkyJsonSprite,
    };
    use serde_json::json;
    use std::{collections::BTreeMap, path::PathBuf};

    #[test]
    fn a_document_reads_its_skies_by_key_in_camel_case() {
        let text = json!({
            "version": 2,
            "main": {
                "runtimeState": {
                    "skies": {
                        "noon": {
                            "background": {
                                "kind": "cube",
                                "posX": "noon/pos-x.png",
                                "negX": "noon/neg-x.png",
                                "posY": "noon/pos-y.png",
                                "negY": "noon/neg-y.png",
                                "posZ": "noon/pos-z.png",
                                "negZ": "noon/neg-z.png"
                            },
                            "strength": 0.5,
                            "sprites": [{
                                "image": "noon/sun.png",
                                "width": 8.04,
                                "rotation": [0.0, 0.0, 0.0, 1.0],
                                "sun": true
                            }]
                        },
                        "wide": {
                            "background": { "kind": "equirect", "image": "wide.png" },
                            "strength": 1.0,
                            "sprites": []
                        },
                        "flat": {
                            "background": { "kind": "color", "color": "#9EC6EA80" },
                            "strength": 1.0,
                            "sprites": []
                        }
                    }
                }
            }
        });

        let file: SkyJsonFile = serde_json::from_value(text.clone()).unwrap();
        let face = |name: &str| PathBuf::from(format!("noon/{name}.png"));

        assert_eq!(
            file,
            SkyJsonFile {
                version: 2,
                main: SkyJsonMain {
                    runtime_state: SkyJsonRuntimeState {
                        skies: BTreeMap::from([
                            (
                                "noon".to_owned(),
                                SkyJsonSky {
                                    background: SkyJsonBackground::Cube(SkyJsonCube {
                                        pos_x: face("pos-x"),
                                        neg_x: face("neg-x"),
                                        pos_y: face("pos-y"),
                                        neg_y: face("neg-y"),
                                        pos_z: face("pos-z"),
                                        neg_z: face("neg-z"),
                                    }),
                                    strength: 0.5,
                                    sprites: vec![SkyJsonSprite {
                                        image: face("sun"),
                                        width: 8.04,
                                        rotation: [0.0, 0.0, 0.0, 1.0],
                                        sun: true,
                                    }],
                                }
                            ),
                            (
                                "wide".to_owned(),
                                SkyJsonSky {
                                    background: SkyJsonBackground::Equirect {
                                        image: PathBuf::from("wide.png")
                                    },
                                    strength: 1.0,
                                    sprites: Vec::new(),
                                }
                            ),
                            (
                                "flat".to_owned(),
                                SkyJsonSky {
                                    background: SkyJsonBackground::Color {
                                        color: SkyColor([0x9E, 0xC6, 0xEA, 0x80])
                                    },
                                    strength: 1.0,
                                    sprites: Vec::new(),
                                }
                            ),
                        ]),
                    },
                },
            }
        );
        assert_eq!(serde_json::to_value(&file).unwrap(), text);
    }

    #[test]
    fn a_sky_defaults_its_strength_and_sprites_and_rejects_unknown_keys() {
        let sky: SkyJsonSky = serde_json::from_value(
            json!({ "background": { "kind": "color", "color": "#FFFFFF" } }),
        )
        .unwrap();
        assert_eq!((sky.strength, sky.sprites.len()), (1.0, 0));

        let extra = json!({ "background": { "kind": "color", "color": "#FFFFFF" }, "fog": 1 });
        assert!(serde_json::from_value::<SkyJsonSky>(extra).is_err());
    }
}
