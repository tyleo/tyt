use crate::{Dependencies, Result, Script, embed_blender_script, select_object_names};
use clap::Parser;
use std::{ffi::OsString, path::PathBuf};

/// The Blender script that applies the modify operations to named objects.
const FBX_MODIFY_PY: Script = embed_blender_script!("fbx_modify.py");

/// Applies mutating operations to matched objects in an FBX file.
#[derive(Clone, Debug, Parser)]
pub struct Modify {
    /// The input FBX file.
    #[arg(value_name = "input-fbx")]
    input_fbx: PathBuf,

    /// Gitignore-style pattern selecting object hierarchy paths, with more
    /// passed via `--select`. A bare name matches at any depth, a slashed
    /// pattern anchors to a scene root, and `**/name/**` selects a whole
    /// subtree.
    #[arg(value_name = "pattern")]
    pattern: String,

    /// Additional patterns unioned with the positional `pattern`. Repeatable.
    #[arg(value_name = "select", long)]
    select: Vec<String>,

    /// The output FBX file to write. When omitted, the input file is
    /// overwritten.
    #[arg(value_name = "output-fbx")]
    output_fbx: Option<PathBuf>,

    /// Removes all materials from matched mesh objects and deletes any
    /// material datablocks left with no users.
    #[arg(value_name = "clear-materials", long)]
    clear_materials: bool,
}

impl Modify {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        let mut patterns = vec![self.pattern];
        patterns.extend(self.select);
        let matched_names = select_object_names(&dependencies, &self.input_fbx, &patterns)?;

        let output_fbx = self.output_fbx.unwrap_or_else(|| self.input_fbx.clone());
        let mut args: Vec<OsString> = vec![
            self.input_fbx.into(),
            output_fbx.into(),
            self.clear_materials.to_string().into(),
            matched_names.len().to_string().into(),
        ];
        args.extend(matched_names.into_iter().map(OsString::from));

        dependencies.exec_temp_blender_script_with_stdout(&FBX_MODIFY_PY, args)
    }
}
