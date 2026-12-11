use crate::{Dependencies, Error, Prefs, RelConfig, Result};
use std::{
    env,
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
};
use ty_preferences::{
    DependenciesImpl as PrefsDependenciesImpl, JsoncCodec, load_prefs_from_dir, load_sources_prefs,
    resolve_git_root_dir,
};

/// Concrete implementation of filesystem operations.
#[derive(Clone, Copy, Debug, Default)]
pub struct DependenciesImpl;

impl Dependencies for DependenciesImpl {
    fn create_dir_all(&self, path: &Path) -> Result<()> {
        Ok(fs::create_dir_all(path)?)
    }

    fn current_dir(&self) -> Result<PathBuf> {
        Ok(env::current_dir()?)
    }

    fn exec_rg<I, S>(&self, args: I) -> Result<Vec<u8>>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        tyt_injection::exec_map("rg", args, Error::IO, Error::Rg)
    }

    fn rel_config(&self) -> Result<RelConfig> {
        let git_root = resolve_git_root_dir()?.ok_or(Error::ConfigNotFound)?;

        // `.tytconfig` is merged first so that any duplicate key in
        // `.tytusrconfig` overwrites it.
        let sources = [
            (git_root.as_path(), ".tytconfig"),
            (git_root.as_path(), ".tytusrconfig"),
        ];

        let layers =
            load_sources_prefs::<Prefs>(&PrefsDependenciesImpl, &JsoncCodec, &sources, "fs")?;

        if layers.is_empty() {
            return Err(Error::ConfigNotFound);
        }

        let bases = layers
            .into_iter()
            .flat_map(|layer| layer.prefs.rel.unwrap_or_default())
            .map(|(name, value)| (name, git_root.join(value)))
            .collect();

        Ok(RelConfig {
            config_dir: git_root,
            bases,
        })
    }

    fn rename(&self, from: &Path, to: &Path) -> Result<()> {
        Ok(fs::rename(from, to)?)
    }

    fn scratch_dir(&self) -> Result<PathBuf> {
        let git_root = resolve_git_root_dir()?.ok_or(Error::ScratchDirNotConfigured)?;

        let prefs: Option<Prefs> = load_prefs_from_dir(
            &PrefsDependenciesImpl,
            &JsoncCodec,
            &git_root,
            ".tytconfig",
            "fs",
        )?;

        let scratch_dir = prefs
            .and_then(|prefs| prefs.move_to_scratch?.scratch_dir)
            .ok_or(Error::ScratchDirNotConfigured)?;
        Ok(git_root.join(scratch_dir))
    }

    fn write_stdout(&self, contents: &[u8]) -> Result<()> {
        Ok(tyt_injection::write_stdout(contents)?)
    }
}
