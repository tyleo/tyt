use branded_id::{IdVec, U32Id};
use sdfcore::{
    SdfHierarchyNode, SdfHierarchyNodeKind, SdfMain, SdfMaterial, SdfObject, SdfProperty,
    SdfPropertyValue, SdfShape3d, SdfState, SdfStep, SdfStepMaterial,
};
use ty_math::TyVector3F64;

/// A model of one sphere under one material, as one part.
pub fn test_main() -> SdfMain {
    SdfMain::new(SdfState {
        shapes3d: IdVec::from(vec![SdfShape3d::Sphere {
            center: TyVector3F64::new(0.0, 0.5, 0.0),
            radius: 0.25,
        }]),
        materials: IdVec::from(vec![SdfMaterial::Material {
            properties: vec![SdfProperty {
                name: "baseColor".to_owned(),
                value: SdfPropertyValue::Vec4Float([0.58, 0.48, 0.35, 1.0]),
            }],
        }]),
        steps: IdVec::from(vec![SdfStep::Add {
            name: "ball".to_owned(),
            shape_id: U32Id::from_u32(0),
            material: SdfStepMaterial::Material(U32Id::from_u32(0)),
        }]),
        objects: IdVec::from(vec![SdfObject {
            name: "ball".to_owned(),
            step_ids: vec![U32Id::from_u32(0)],
        }]),
        hierarchy_nodes: IdVec::from(vec![SdfHierarchyNode {
            name: "ball".to_owned(),
            pivot: TyVector3F64::ZERO,
            offset: TyVector3F64::ZERO,
            rotation: Vec::new(),
            kind: SdfHierarchyNodeKind::Node {
                joint: false,
                child_object_ids: vec![U32Id::from_u32(0)],
                child_node_ids: Vec::new(),
            },
        }]),
        root_hierarchy_node_ids: vec![U32Id::from_u32(0)],
        ..SdfState::default()
    })
    .expect("the test model follows every rule")
}
