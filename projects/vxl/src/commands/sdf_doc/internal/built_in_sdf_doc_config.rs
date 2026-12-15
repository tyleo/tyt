use crate::commands::SdfDocConfig;
use ty_preferences::{DeserializePrefs, JsoncCodec};

/// The `sdfDoc` section of vxl's built-in layer, which loads before every
/// `.vxlconfig` layer.
pub fn built_in_sdf_doc_config() -> SdfDocConfig {
    JsoncCodec
        .deserialize_prefs(include_bytes!("built_in.vxlconfig"), "sdfDoc")
        .expect("the built-in layer reads as a `.vxlconfig`")
        .expect("the built-in layer holds an `sdfDoc` section")
}

#[cfg(test)]
mod tests {
    use crate::commands::built_in_sdf_doc_config;
    use sdfj::SdfjFile;
    use sdfj_sdfcore::from_sdfj_file;
    use serde_json::{Value, json};
    use voxsmith::{
        dependencies::DependenciesImpl as VoxsmithDependenciesImpl,
        operations::sdf_doc::{SdfSampleOptions, sample},
        utilities::{FlattenMode, GridResolution, VoxelFrame},
    };

    /// The built-in `materials` library's document.
    fn materials() -> SdfjFile {
        built_in_sdf_doc_config().build.libraries.embedded["materials"]
            .document
            .clone()
    }

    #[test]
    fn the_materials_library_names_each_material_once_in_index_order() {
        let materials = materials().main.runtime_state;

        let indices: Vec<_> = materials
            .names
            .materials
            .entries()
            .iter()
            .map(|entry| entry.value)
            .collect();

        let count = u32::try_from(materials.materials.len()).unwrap();

        assert_eq!(indices, (0..count).collect::<Vec<_>>());
    }

    #[test]
    fn every_material_and_its_default_shades_pass_the_material_checks() {
        let materials = materials();
        let count = materials.main.runtime_state.materials.len();

        let mut file: Value = serde_json::to_value(&materials).unwrap();
        let state = &mut file["main"]["runtimeState"];
        let entries = state["materials"].as_array_mut().unwrap();
        entries.extend((0..count).flat_map(|shades| {
            (0..3).map(move |index| json!({ "kind": "shade", "shades": shades, "index": index }))
        }));
        state["shades"] = (0..count)
            .map(|base| json!({ "base": base, "color": "baseColor", "count": 3, "spread": 0.05 }))
            .collect();
        state["shapes3d"] = json!([{ "kind": "sphere", "center": [0, 0, 0], "radius": 1 }]);
        state["steps"] = json!([{
            "kind": "add",
            "name": "ball",
            "shape": 0,
            "material": { "kind": "material", "material": 0 },
        }]);
        state["objects"] = json!([{ "name": "materials", "steps": [0] }]);
        state["nodes"] = json!([{
            "kind": "node",
            "name": "materials",
            "pivot": [0, 0, 0],
            "offset": [0, 0, 0],
            "rotation": [],
            "joint": false,
            "childObjects": [0],
            "childNodes": [],
        }]);
        state["rootNodes"] = json!([0]);
        let file: SdfjFile = serde_json::from_value(file).unwrap();

        let options = SdfSampleOptions {
            resolution: GridResolution::VoxelSize(0.5),
            frame: VoxelFrame::World,
            flatten: FlattenMode::None,
            record_writes: false,
        };
        let sampling = sample(
            &VoxsmithDependenciesImpl,
            &from_sdfj_file(&file).unwrap(),
            &options,
        )
        .unwrap();

        assert_eq!(sampling.materials.len(), count * 4);
    }
}
