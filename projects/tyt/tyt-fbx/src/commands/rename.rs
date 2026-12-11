use crate::{Dependencies, Error, Result, Script, embed_blender_script, select_object_names};
use clap::Parser;
use std::{
    ffi::OsString,
    io::{Error as IOError, ErrorKind},
    path::PathBuf,
};

/// The Blender script that renames objects from old/new name pairs.
const FBX_RENAME_OBJECTS_PY: Script = embed_blender_script!("fbx_rename_objects.py");

/// Renames every object whose hierarchy path matches a selection pattern. The
/// new name for each matched object is composed as
/// `{prefix}{name-or-old}{suffix}{suffix-num}`, where any omitted piece is
/// treated as empty and `name-or-old` is `--name` when set, otherwise the
/// object's existing name. Matches any object type: `MESH`, `ARMATURE`,
/// `EMPTY`, `LIGHT`, `CAMERA`, and so on.
#[derive(Clone, Debug, Parser)]
pub struct Rename {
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

    /// Replaces the existing object name with this value as `name-or-old` in
    /// the composed new name. When omitted, each object's current name is
    /// used.
    #[arg(value_name = "name", long = "name")]
    name: Option<String>,

    /// Prepended to the composed new name.
    #[arg(value_name = "prefix", long = "prefix")]
    prefix: Option<String>,

    /// Appended to the composed new name before the numeric suffix.
    #[arg(value_name = "suffix", long = "suffix")]
    suffix: Option<String>,

    /// Appends a numeric suffix to each matched object. Takes up to two values
    /// `[<start>] [<pad>]`: `start` (`u32`, default `0`) is the first number
    /// used, and `pad` (`bool`, default `false`) zero-pads every number to the
    /// width of the largest number produced when true. Digits only, with no
    /// implicit separator; use `--suffix "-"` for `name-0, name-1, ...`.
    #[arg(
        value_names = ["start", "pad"],
        long = "suffix-num",
        num_args = 0..=2,
    )]
    suffix_num: Option<Vec<String>>,
}

impl Rename {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        let suffix_num = match self.suffix_num {
            None => None,

            Some(v) => {
                let start = match v.first() {
                    Some(s) => s.parse::<u32>().map_err(|e| {
                        Error::IO(IOError::new(
                            ErrorKind::InvalidInput,
                            format!("invalid --suffix-num start '{s}': {e}"),
                        ))
                    })?,

                    None => 0,
                };
                let pad = match v.get(1) {
                    Some(p) => p.parse::<bool>().map_err(|e| {
                        Error::IO(IOError::new(
                            ErrorKind::InvalidInput,
                            format!("invalid --suffix-num pad '{p}': {e}"),
                        ))
                    })?,

                    None => false,
                };
                Some((start, pad))
            }
        };

        let mut patterns = vec![self.pattern];
        patterns.extend(self.select);
        let matched_names = select_object_names(&dependencies, &self.input_fbx, &patterns)?;

        let width = match suffix_num {
            Some((start, true)) => (start + matched_names.len() as u32 - 1).to_string().len(),
            _ => 0,
        };

        let prefix = self.prefix.as_deref().unwrap_or("");
        let suffix = self.suffix.as_deref().unwrap_or("");

        let output_fbx = self.output_fbx.unwrap_or_else(|| self.input_fbx.clone());
        let mut args: Vec<OsString> = vec![
            self.input_fbx.into(),
            output_fbx.into(),
            matched_names.len().to_string().into(),
        ];
        for (i, old) in matched_names.into_iter().enumerate() {
            let base = self.name.as_deref().unwrap_or(&old);
            let num = match suffix_num {
                Some((start, _)) => format!("{:0>width$}", start + i as u32),
                None => String::new(),
            };
            let new = format!("{prefix}{base}{suffix}{num}");
            args.push(old.into());
            args.push(new.into());
        }

        dependencies.exec_temp_blender_script_with_stdout(&FBX_RENAME_OBJECTS_PY, args)
    }
}
