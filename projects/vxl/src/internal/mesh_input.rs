use crate::{Result, cli_value_parser, resolve_read_format};
use clap::Args;
use meshconv::ReadFormat;
use std::path::PathBuf;

/// The input mesh document and the format to read it as, shared by every
/// command that takes one.
#[derive(Clone, Debug, Args)]
pub struct MeshInput {
    /// The input mesh file, in any supported format.
    #[arg(value_name = "input")]
    pub path: PathBuf,

    /// Source format of the input. Defaults to the format its extension
    /// implies.
    #[arg(value_name = "from", long, value_parser = cli_value_parser::<ReadFormat>())]
    from: Option<ReadFormat>,
}

impl MeshInput {
    /// The format to read the input as, `--from` or else the one the
    /// extension implies. Errors when neither gives one.
    pub fn resolve_format(&self) -> Result<ReadFormat> {
        resolve_read_format(
            self.from,
            &self.path,
            ReadFormat::from_extension,
            "input",
            "--from",
        )
    }
}
