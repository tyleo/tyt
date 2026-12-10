use branded_id::{IdVec, U32Id};
use sdfcore::{
    SdfHierarchyNode, SdfMain, SdfMaterial, SdfObject, SdfShape3d, SdfState, SdfStep,
    SdfStepMaterial,
};
use ty_math::TyVector3F64;

/// A model whose root part `model` holds the parts `a` and `b`, which both
/// place the part `leaf` and its unit box. Every part turns about
/// `[0.5, 0, 0]`, `a` moves by `[2, 0, 0]`, and `b` moves by `[0, b_y, 0]`.
pub fn shared_leaf_main(b_y: f64) -> SdfMain {
    let node =
        |name: &str, offset: [f64; 3], objects: Vec<u32>, nodes: Vec<u32>| SdfHierarchyNode {
            name: name.to_string(),
            pivot: TyVector3F64::new(0.5, 0.0, 0.0),
            offset: TyVector3F64::from_array(offset),
            rotation: Vec::new(),
            joint: false,
            child_object_ids: objects.into_iter().map(U32Id::from_u32).collect(),
            child_node_ids: nodes.into_iter().map(U32Id::from_u32).collect(),
        };

    SdfMain::new(SdfState {
        shapes3d: IdVec::from_vec(vec![SdfShape3d::Box {
            min: TyVector3F64::ZERO,
            max: TyVector3F64::ONE,
            round: 0.0,
        }]),
        materials: IdVec::from_vec(vec![SdfMaterial::Material {
            properties: Vec::new(),
        }]),
        steps: IdVec::from_vec(vec![SdfStep::Add {
            name: "cube".to_string(),
            shape_id: U32Id::from_u32(0),
            material: SdfStepMaterial::Material(U32Id::from_u32(0)),
        }]),
        objects: IdVec::from_vec(vec![SdfObject {
            name: "leaf".to_string(),
            step_ids: vec![U32Id::from_u32(0)],
        }]),
        hierarchy_nodes: IdVec::from_vec(vec![
            node("leaf", [0.0; 3], vec![0], Vec::new()),
            node("a", [2.0, 0.0, 0.0], Vec::new(), vec![0]),
            node("b", [0.0, b_y, 0.0], Vec::new(), vec![0]),
            node("model", [0.0; 3], Vec::new(), vec![1, 2]),
        ]),
        root_hierarchy_node_ids: vec![U32Id::from_u32(3)],
        ..SdfState::default()
    })
    .unwrap()
}
