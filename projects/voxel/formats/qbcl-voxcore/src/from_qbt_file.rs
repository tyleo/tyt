use crate::{
    QbtExtNode, QbtVoxMain, Result, base_color_palette, grid_object, qbt_ext_from_file, translation,
};
use branded_id::U32Id;
use qbcl::qbt::{QbtFile, QbtMatrix, QbtNode};
use std::collections::{BTreeMap, HashMap};
use ty_math::TyTransformF64;
use voxcore::{
    BVoxHierarchyNode, BVoxMaterial, BVoxPalette, VoxHierarchyNode, VoxHierarchyNodeKind, VoxMain,
    VoxObject,
};

/// Loads a decoded Qubicle Binary Tree [`QbtFile`] into a [`QbtVoxMain`], the
/// inverse of [`to_qbt_file`](crate::to_qbt_file()). Matrix and compound grids
/// become objects sharing one `baseColor` palette, and the scene tree becomes
/// the hierarchy nodes, each named for its scene node at its position. The rest
/// of the Qubicle state goes to the ext, the per-node part keyed by node id.
/// The per-voxel visibility masks are not kept: the writer derives them from
/// the grid.
///
/// Errors on a matrix grid that exceeds the dense limit or whose voxels do not
/// fill it, or on a cross-reference the checked insertions reject.
pub fn from_qbt_file(file: &QbtFile) -> Result<QbtVoxMain> {
    let mut main = VoxMain::default();
    let mut nodes = BTreeMap::new();

    let mut matrices = Vec::new();
    collect_matrices(&file.root, &mut matrices);
    let solid_colors = matrices
        .iter()
        .flat_map(|matrix| &matrix.voxels)
        .filter(|voxel| !voxel.is_empty())
        .map(|voxel| [voxel.r, voxel.g, voxel.b]);
    let (palette_id, material_ids) = base_color_palette(&mut main, solid_colors);

    let root_id = build_node(&file.root, &mut main, palette_id, &material_ids, &mut nodes)?;
    main.set_root_hierarchy_node_ids(vec![root_id])?;

    Ok(main.put_ext(qbt_ext_from_file(file, nodes)))
}

/// Builds the hierarchy node for one scene node and its subtree, adding it
/// and any objects to `main` and its provenance to `nodes` under the new
/// node's id. Returns that id.
fn build_node(
    node: &QbtNode,
    main: &mut VoxMain<()>,
    palette_id: U32Id<BVoxPalette>,
    material_ids: &HashMap<[u8; 3], U32Id<BVoxMaterial>>,
    nodes: &mut BTreeMap<U32Id<BVoxHierarchyNode>, QbtExtNode>,
) -> Result<U32Id<BVoxHierarchyNode>> {
    let (node_id, entry) = match node {
        QbtNode::Matrix(matrix) => {
            // The matrix grid becomes the object's build volume directly. It
            // may carry empty margin.
            let object = build_object(matrix, palette_id, material_ids)?;
            let object_id = main.retain_object(object)?;
            let hierarchy = VoxHierarchyNode {
                name: matrix.name.clone(),
                transform: translation(matrix.position),
                kind: VoxHierarchyNodeKind::Node {
                    child_node_ids: Vec::new(),
                    child_object_ids: vec![object_id],
                },
            };
            let node_id = main.retain_hierarchy_node(hierarchy)?;
            let entry = QbtExtNode::Matrix {
                local_scale: matrix.local_scale,
                pivot: matrix.pivot,
            };
            (node_id, entry)
        }

        QbtNode::Model(model) => {
            let mut child_node_ids = Vec::with_capacity(model.children.len());
            for child in &model.children {
                child_node_ids.push(build_node(child, main, palette_id, material_ids, nodes)?);
            }
            let hierarchy = VoxHierarchyNode {
                name: String::new(),
                transform: TyTransformF64::default(),
                kind: VoxHierarchyNodeKind::Node {
                    child_node_ids,
                    child_object_ids: Vec::new(),
                },
            };
            let node_id = main.retain_hierarchy_node(hierarchy)?;
            (node_id, QbtExtNode::Model)
        }

        QbtNode::Compound(compound) => {
            let mut child_node_ids = Vec::with_capacity(compound.children.len());
            for child in &compound.children {
                child_node_ids.push(build_node(child, main, palette_id, material_ids, nodes)?);
            }
            // The compound grid becomes the object's build volume directly.
            // It may carry empty margin.
            let object = build_object(&compound.matrix, palette_id, material_ids)?;
            let object_id = main.retain_object(object)?;
            let hierarchy = VoxHierarchyNode {
                name: compound.matrix.name.clone(),
                transform: translation(compound.matrix.position),
                kind: VoxHierarchyNodeKind::Node {
                    child_node_ids,
                    child_object_ids: vec![object_id],
                },
            };
            let node_id = main.retain_hierarchy_node(hierarchy)?;
            let entry = QbtExtNode::Compound {
                local_scale: compound.matrix.local_scale,
                pivot: compound.matrix.pivot,
            };
            (node_id, entry)
        }

        QbtNode::Unknown(unknown) => {
            let hierarchy = VoxHierarchyNode {
                name: String::new(),
                transform: TyTransformF64::default(),
                kind: VoxHierarchyNodeKind::Node {
                    child_node_ids: Vec::new(),
                    child_object_ids: Vec::new(),
                },
            };
            let node_id = main.retain_hierarchy_node(hierarchy)?;
            let entry = QbtExtNode::Unknown {
                type_id: unknown.type_id,
                data: unknown.data.clone(),
            };
            (node_id, entry)
        }
    };
    nodes.insert(node_id, entry);
    Ok(node_id)
}

/// Collects the matrix and compound grids of a node and its subtree, in tree
/// order.
fn collect_matrices<'a>(node: &'a QbtNode, matrices: &mut Vec<&'a QbtMatrix>) {
    match node {
        QbtNode::Matrix(matrix) => matrices.push(matrix),

        QbtNode::Model(model) => {
            for child in &model.children {
                collect_matrices(child, matrices);
            }
        }

        QbtNode::Compound(compound) => {
            matrices.push(&compound.matrix);
            for child in &compound.children {
                collect_matrices(child, matrices);
            }
        }

        QbtNode::Unknown(_) => {}
    }
}

/// Builds an object from a matrix grid.
fn build_object(
    matrix: &QbtMatrix,
    palette_id: U32Id<BVoxPalette>,
    material_ids: &HashMap<[u8; 3], U32Id<BVoxMaterial>>,
) -> Result<VoxObject> {
    grid_object(
        matrix.size,
        matrix.voxels.len(),
        palette_id,
        material_ids,
        |x, y, z| {
            let voxel = matrix.voxel(x, y, z).expect("a full grid has every cell");
            (!voxel.is_empty()).then_some([voxel.r, voxel.g, voxel.b])
        },
    )
}

#[cfg(test)]
mod tests {
    use crate::{from_qbt_file, to_qbt_file};
    use qbcl::qbt::QbtFile;

    /// A file with no solid voxels reads an empty palette and writes back.
    #[test]
    fn a_file_with_no_solid_voxels_reads_an_empty_palette() {
        let main = from_qbt_file(&QbtFile::default()).unwrap();

        let (_, palette) = main.iter_palettes().next().unwrap();
        assert_eq!(palette.iter_materials().count(), 0);

        to_qbt_file(&main).unwrap();
    }
}
