use crate::{GltfExt, GltfExtScene, GltfMeshMain};
use meshdoc::{MeshExt, MeshMain};

/// Gives a bare main a synthesized [`GltfExt`], the main
/// [`to_gltf_file`](crate::to_gltf_file()) writes as a file synthesized from
/// the document. Each entity's entry is the one its ext retain hook gives, the
/// one a retain after the load also gets. An image over its own bytes embeds,
/// and one over a file references it. The document is not reshaped, because
/// glTF holds everything the document does.
pub fn to_gltf_mesh_main(main: MeshMain<()>) -> GltfMeshMain {
    let mut ext = GltfExt {
        scenes: vec![GltfExtScene {
            node_ids: main.root_hierarchy_node_ids().to_vec(),
            ..Default::default()
        }],
        default_scene: Some(0),
        ..Default::default()
    };

    ext.asset.generator = Some(concat!("gltf-meshdoc ", env!("CARGO_PKG_VERSION")).to_owned());

    let state = main.state();
    let synthesized = "the gltf ext retain hooks accept every live entity";

    for (node_id, _) in main.iter_hierarchy_nodes() {
        ext.hierarchy_node_did_retain(state, node_id)
            .expect(synthesized);
    }

    for (object_id, _) in main.iter_objects() {
        ext.object_did_retain(state, object_id).expect(synthesized);
    }

    for (material_id, _) in main.iter_materials() {
        ext.material_did_retain(state, material_id)
            .expect(synthesized);
    }

    for (texture_id, _) in main.iter_textures() {
        ext.texture_did_retain(state, texture_id)
            .expect(synthesized);
    }

    for (image_id, _) in main.iter_images() {
        ext.image_did_retain(state, image_id).expect(synthesized);
    }

    main.put_ext(ext)
}
