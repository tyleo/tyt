use crate::operations::sdf_doc::{add, cuboid, parts_main};
use branded_id::U32Id;
use sdfcore::{SdfHierarchyNodeKind, SdfMain, SdfObject};

/// [`parts_main`] with the part `pebble` a flipbook of two frames: the pebble's
/// cell, then the 2x1x1 `bar` from the same corner. The flipbook rests on the
/// bar.
pub fn flipbook_main() -> SdfMain {
    let mut state = parts_main().into_state();

    state
        .shapes3d
        .push(cuboid([6.0, 0.0, 0.0], [8.0, 1.0, 1.0]));
    state.steps.push(add("bar", 3, 2));

    state.objects.push(SdfObject {
        name: "pebble".to_string(),
        step_ids: vec![U32Id::from_u32(3)],
    });

    state.hierarchy_nodes[U32Id::from_u32(1).to_usize_id()].kind = SdfHierarchyNodeKind::Flipbook {
        rest_frame: 1,
        frame_ids: vec![U32Id::from_u32(2), U32Id::from_u32(3)],
    };

    SdfMain::new(state).unwrap()
}
