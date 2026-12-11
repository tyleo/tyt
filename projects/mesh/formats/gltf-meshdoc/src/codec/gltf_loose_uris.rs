use crate::{Result, codec::parse_gltf_bytes, file_uris_of_root};

/// The relative URIs the bytes of a `.gltf` or `.glb` file reference, the loose
/// files a caller reads beside the primary before
/// [`from_gltf_bytes`](crate::codec::from_gltf_bytes()): every buffer and image
/// URI that is not a data URI, and every file a material's or mesh's
/// `extras.vxl.values` entry references, each once, in reference order.
pub fn gltf_loose_uris(bytes: &[u8]) -> Result<Vec<String>> {
    let (root, _) = parse_gltf_bytes(bytes)?;

    let buffer_uris = root
        .buffers
        .iter()
        .filter_map(|buffer| buffer.uri.clone())
        .filter(|uri| !uri.starts_with("data:"));

    let mut uris: Vec<String> = Vec::new();

    for uri in buffer_uris.chain(file_uris_of_root(&root)?) {
        if !uris.contains(&uri) {
            uris.push(uri);
        }
    }

    Ok(uris)
}

#[cfg(test)]
mod tests {
    use crate::codec::gltf_loose_uris;

    #[test]
    fn lists_relative_uris_once_and_skips_data_uris() {
        let json = br#"{
            "asset": { "version": "2.0" },
            "buffers": [ { "byteLength": 4, "uri": "scene.bin" } ],
            "images": [
                { "uri": "skin.png" },
                { "uri": "data:image/png;base64,AAAA" },
                { "uri": "skin.png" }
            ],
            "materials": [
                { "extras": { "vxl": { "values": { "rows": { "uri": "values.json" } } } } }
            ],
            "meshes": [
                {
                    "primitives": [ { "attributes": { "POSITION": 0 } } ],
                    "extras": { "vxl": { "values": { "rows": { "uri": "values.json" }, "n": 1 } } }
                }
            ],
            "accessors": [ { "componentType": 5126, "count": 0, "type": "VEC3" } ]
        }"#;

        assert_eq!(
            gltf_loose_uris(json).unwrap(),
            ["scene.bin", "skin.png", "values.json"]
        );
    }
}
