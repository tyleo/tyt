use crate::{
    DependenciesImpl, ResolvePrefsPaths, Result,
    commands::{ObjectRender, load_render_profile_set},
};
use clap::Parser;
use std::{
    io::Result as IOResult,
    path::{Path, PathBuf},
};
use ty_preferences::{
    Dependencies as PreferencesDependencies, PrefsPaths, resolve_prefs_paths_from_cwd,
};
use voxsmith::operations::object::RenderRecord;

/// The record `vxl object render --profile <profile>` lowers into when it
/// runs in `directory`, or `None` where no `.vxlconfig` layer over
/// `directory` holds the profile. Errors as the command does on its
/// profiles.
pub fn profile_render_record(directory: &Path, profile: &str) -> Result<Option<RenderRecord>> {
    let profiles = load_render_profile_set(&Within(directory.to_owned()))?;

    if profiles.get("", profile).is_err() {
        return Ok(None);
    }

    let render = ObjectRender::try_parse_from(["render", "model.voxj", "--profile", profile])
        .expect("a profile's name parses as `--profile`");

    let (record, _) = render.record(&profiles, &DependenciesImpl)?;

    Ok(Some(record))
}

/// vxl's dependencies with `.vxlconfig` layers over a directory in place of
/// the working directory's.
struct Within(PathBuf);

impl PreferencesDependencies for Within {
    fn read_file(&self, path: &Path) -> IOResult<Option<Vec<u8>>> {
        PreferencesDependencies::read_file(&DependenciesImpl, path)
    }

    fn write_file(&self, path: &Path, contents: &[u8]) -> IOResult<()> {
        PreferencesDependencies::write_file(&DependenciesImpl, path, contents)
    }
}

impl ResolvePrefsPaths for Within {
    fn resolve_prefs_paths(&self) -> IOResult<PrefsPaths> {
        resolve_prefs_paths_from_cwd(self.0.clone())
    }
}
