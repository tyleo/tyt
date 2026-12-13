use crate::{DecodeVoxjJson, Error, Result};
use voxj::VoxjFile;

/// Decodes `.voxj` JSON bytes into a [`VoxjFile`] through `dependencies`.
pub fn from_voxj_file_bytes<D: DecodeVoxjJson>(dependencies: &D, bytes: &[u8]) -> Result<VoxjFile> {
    dependencies.decode_voxj_json(bytes).map_err(Error::Json)
}

#[cfg(all(test, feature = "impl"))]
mod tests {
    use crate::{
        DependenciesImpl, Error, from_voxj_file_bytes, from_voxj_or_voxjz_file_bytes,
        from_voxjz_file_bytes, to_voxj_file_bytes, to_voxj_pretty_file_bytes, to_voxjz_file_bytes,
        unwrap_voxjz,
    };
    use flate2::Crc;
    use serde_json::{Value, json};
    use voxj::{
        VoxjFile, VoxjHierarchyNode, VoxjMain, VoxjMap, VoxjMapEntry, VoxjObject,
        VoxjPositionBlock, VoxjRuntimeState, VoxjSampleBlock, VoxjTransform, VoxjValue,
        VoxjValuePool,
    };

    fn document() -> VoxjFile {
        VoxjFile {
            version: 1,
            main: VoxjMain {
                runtime_state: VoxjRuntimeState {
                    value_pools: Vec::new(),
                    palettes: Vec::new(),
                    objects: vec![VoxjObject {
                        name: "o".to_owned(),
                        layers: vec![0],
                        bounds: [2, 1, 1],
                        origin: [0, 0, 0],
                        voxel_positions: VoxjPositionBlock::RawJson(vec![[0, 0, 0], [1, 0, 0]]),
                        voxel_samples: VoxjSampleBlock::RawJson(vec![vec![1, 2]]),
                    }],
                    nodes: vec![VoxjHierarchyNode::Node {
                        name: "o".to_owned(),
                        child_nodes: Vec::new(),
                        child_objects: vec![0],
                        transform: VoxjTransform {
                            position: [0.0; 3],
                            rotation: [0.0, 0.0, 0.0, 1.0],
                            scale: [1.0; 3],
                        },
                    }],
                    root_nodes: vec![0],
                    animations: Vec::new(),
                },
                edit_state: None,
                ext: None,
            },
        }
    }

    fn document_with_ext(ext: Value) -> VoxjFile {
        let mut file = document();
        file.main.ext = Some(serde_json::from_value::<VoxjMap>(ext).unwrap());
        file
    }

    #[test]
    fn voxj_round_trips_document_and_ext() {
        let file = document_with_ext(json!({ "vmax": { "scene": { "v": 4 } } }));
        let bytes = to_voxj_file_bytes(&DependenciesImpl, &file).unwrap();
        assert_eq!(
            from_voxj_file_bytes(&DependenciesImpl, &bytes).unwrap(),
            file
        );
    }

    #[test]
    fn voxj_without_ext_omits_the_field() {
        let file = document();
        let bytes = to_voxj_file_bytes(&DependenciesImpl, &file).unwrap();
        assert!(
            !String::from_utf8(bytes.clone())
                .unwrap()
                .contains("\"ext\"")
        );
        let decoded = from_voxj_file_bytes(&DependenciesImpl, &bytes).unwrap();
        assert_eq!(decoded, file);
        assert!(decoded.main.ext.is_none());
    }

    // These three values mis-parse by one ULP without serde_json's
    // float_roundtrip feature, so this round trip proves the manifest
    // carries it.
    #[test]
    fn seventeen_digit_floats_save_and_load_byte_identical() {
        let mut file = document();
        file.main.runtime_state.value_pools = vec![VoxjValuePool::Float(vec![
            0.0009105809506465125,
            0.21586050011389926,
            0.9734452903984125,
        ])];
        let bytes = to_voxj_file_bytes(&DependenciesImpl, &file).unwrap();
        let reloaded = from_voxj_file_bytes(&DependenciesImpl, &bytes).unwrap();
        assert_eq!(
            to_voxj_file_bytes(&DependenciesImpl, &reloaded).unwrap(),
            bytes
        );
    }

    #[test]
    fn voxjz_stores_the_compact_document_as_main_voxj() {
        let file = document();
        let member = to_voxj_file_bytes(&DependenciesImpl, &file).unwrap();
        let zip = to_voxjz_file_bytes(&DependenciesImpl, &file).unwrap();

        // The archive's CRC matches flate2's.
        let mut crc = Crc::new();
        crc.update(&member);
        assert_eq!(zip[14..18], crc.sum().to_le_bytes());
        assert_eq!(&zip[30..39], b"main.voxj");

        assert_eq!(unwrap_voxjz(&DependenciesImpl, &zip).unwrap(), member);
    }

    #[test]
    fn voxjz_round_trips_and_detection_dispatches() {
        let file = document_with_ext(json!({ "k": 1 }));
        let zip = to_voxjz_file_bytes(&DependenciesImpl, &file).unwrap();
        assert_eq!(
            from_voxjz_file_bytes(&DependenciesImpl, &zip).unwrap(),
            file
        );

        // Detection: leading PK -> voxjz, leading { -> voxj.
        assert_eq!(
            from_voxj_or_voxjz_file_bytes(&DependenciesImpl, &zip).unwrap(),
            file
        );
        let json = to_voxj_file_bytes(&DependenciesImpl, &file).unwrap();
        assert_eq!(
            from_voxj_or_voxjz_file_bytes(&DependenciesImpl, &json).unwrap(),
            file
        );
    }

    #[test]
    fn a_malformed_voxjz_archive_is_invalid() {
        // A truncated local header, then a whole header over a broken stream.
        let mut broken_stream = b"PK\x03\x04".to_vec();
        broken_stream.resize(30, 0);
        broken_stream.extend_from_slice(&[0xFF, 0xFF, 0xFF]);

        for bytes in [&b"PK\x03\x04short"[..], &broken_stream] {
            assert!(matches!(
                from_voxjz_file_bytes(&DependenciesImpl, bytes),
                Err(Error::Invalid(_))
            ));
        }
    }

    #[test]
    fn a_document_without_a_json_form_fails_to_write() {
        let mut nan_transform = document();
        let VoxjHierarchyNode::Node { transform, .. } =
            &mut nan_transform.main.runtime_state.nodes[0]
        else {
            panic!("a node, not a flipbook");
        };
        transform.position[0] = f64::NAN;

        let mut nan_json_value = document();
        nan_json_value.main.runtime_state.value_pools =
            vec![VoxjValuePool::Json(vec![VoxjValue::Number(f64::NAN)])];

        let entry = VoxjMapEntry {
            key: "k".to_owned(),
            value: VoxjValue::Null,
        };
        let mut repeated_ext_key = document();
        repeated_ext_key.main.ext = Some(VoxjMap::new(vec![entry.clone(), entry]));

        for file in [nan_transform, nan_json_value, repeated_ext_key] {
            assert!(matches!(
                to_voxj_file_bytes(&DependenciesImpl, &file),
                Err(Error::Json(_))
            ));
            assert!(matches!(
                to_voxj_pretty_file_bytes(&DependenciesImpl, &file),
                Err(Error::Json(_))
            ));
            assert!(matches!(
                to_voxjz_file_bytes(&DependenciesImpl, &file),
                Err(Error::Json(_))
            ));
        }
    }

    #[test]
    fn undecodable_json_reports_the_parse_failure() {
        let error = from_voxj_file_bytes(&DependenciesImpl, b"not a document").unwrap_err();
        assert!(matches!(error, Error::Json(_)));
        assert!(!error.to_string().is_empty());
    }
}
