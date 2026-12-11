use crate::{
    Dependencies, EditDocument, ParentSelection, RequiredSelection, Result, cli_value_parser,
    load_vox_main, resolve_read_format,
};
use clap::Parser;
use std::path::PathBuf;
use voxconv::ReadFormat;
use voxcore::{BVoxObject, VoxMain};
use voxsmith::operations::object::add_objects;

/// Copies objects from another document. `--select` and `--select-index`
/// choose them in the source. Each source palette a copy references is
/// appended once with its value pools. Each copy goes under the parent node,
/// or else under a new root node named for it. The source's `ext` block is
/// not carried.
#[derive(Clone, Debug, Parser)]
#[command(name = "add")]
pub struct ObjectAdd {
    #[command(flatten)]
    document: EditDocument,

    /// The voxel file to copy objects from, in any supported format.
    #[arg(value_name = "source", long)]
    source: PathBuf,

    /// Format of the source. Defaults to the format its extension implies.
    #[arg(value_name = "source-from", long, value_parser = cli_value_parser::<ReadFormat>())]
    source_from: Option<ReadFormat>,

    #[command(flatten)]
    selection: RequiredSelection<BVoxObject>,

    #[command(flatten)]
    parent: ParentSelection,
}

impl ObjectAdd {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        let source_from = resolve_read_format(
            self.source_from,
            &self.source,
            ReadFormat::from_extension,
            "source",
            "--source-from",
        )?;

        let source: VoxMain = load_vox_main(&dependencies, source_from, &self.source)?;

        let object_ids = self.selection.resolve_objects(&source)?;

        self.document.edit(&dependencies, |main| {
            let parent_id = self.parent.resolve(main)?;

            add_objects(main, source.state(), &object_ids, parent_id)?;

            Ok(())
        })
    }
}
