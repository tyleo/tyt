use crate::{Dependencies, ObjectSelection, Result, VoxelInput};
use std::path::Path;
use voxconv::{WriteFormat, ext::save_with_ext};
use voxsmith::{
    Error as VoxsmithError,
    operations::vox_doc::{keep_objects, scale_scene},
};

/// Converts the `input` document, read as it resolves, into the document at
/// `output`, written as `to`. A `selection` narrows the written document to
/// its objects and the hierarchy to what still places them. A `scene_scale`
/// then scales the scene about the world origin. The source's ext
/// rides through boxed, so a same-format write rebuilds the file exactly and
/// a Voxel Json write keeps another format's ext in its `ext` block.
pub fn convert<D: Dependencies>(
    dependencies: &D,
    input: &VoxelInput,
    output: &Path,
    to: &WriteFormat,
    selection: &ObjectSelection,
    scene_scale: Option<f64>,
) -> Result<()> {
    let mut main = input.load_with_ext(dependencies)?;

    // Without a selector the state rides through untouched. With one, the
    // pruned state is compacted because the writers index by id.
    if selection.has_selectors() {
        let object_ids = selection.resolve(&main)?;

        keep_objects(&mut main, &object_ids)?;

        main.gc().map_err(VoxsmithError::from)?;
    }

    if let Some(scene_scale) = scene_scale {
        scale_scene(&mut main, scene_scale)?;
    }

    Ok(save_with_ext(dependencies, to, main, output)?)
}
