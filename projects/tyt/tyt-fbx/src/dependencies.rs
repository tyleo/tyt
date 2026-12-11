use crate::{COMMON_PY, HierarchyEntry, MeshWithUvs, Result, Script};
use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
};
use ty_math::{TySrgbaF32, TyVector3F64};

/// The side effects FBX commands perform.
pub trait Dependencies {
    /// Creates a fresh temporary directory and returns its path.
    fn create_temp_dir(&self) -> Result<PathBuf>;

    /// Runs Blender headless on `script_py_path` with `script_dir` on the
    /// Python path and returns its stdout.
    fn exec_blender_script<
        P1: AsRef<Path>,
        P2: AsRef<Path>,
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    >(
        &self,
        script_dir: P1,
        script_py_path: P2,
        args: I,
    ) -> Result<Vec<u8>>;

    /// Removes `path` and everything under it.
    fn remove_dir_all<P: AsRef<Path>>(&self, path: P) -> Result<()>;

    /// Writes `contents` to `path`.
    fn write_file<P: AsRef<Path>>(&self, path: P, contents: &[u8]) -> Result<()>;

    /// Writes `contents` to stdout.
    fn write_stdout(&self, contents: &[u8]) -> Result<()>;

    /// Parses the mesh JSON the faces-and-vertices script prints.
    fn parse_mesh_with_uvs_json(&self, json: &[u8]) -> Result<MeshWithUvs>;

    /// Serializes points and their per-texture color layers to JSON.
    fn serialize_points_and_colors_json(
        &self,
        points: &[TyVector3F64],
        colors: &[Vec<TySrgbaF32>],
    ) -> Result<Vec<u8>>;

    /// Loads the image at `path` as RGBA8 pixels with its width and height.
    fn load_image_rgba(&self, path: &Path) -> Result<(Vec<u8>, u32, u32)>;

    /// Displays the image at `path` inline in the terminal.
    fn display_image_in_terminal(&self, path: &Path) -> Result<()>;

    /// Tests each `(path, is_dir)` candidate against gitignore `patterns`.
    fn match_paths(&self, patterns: &[&str], candidates: &[(&str, bool)]) -> Result<Vec<bool>>;

    /// Parses the hierarchy JSON with its transform, bounds, and extents
    /// payloads.
    fn parse_hierarchy_payloads_json(&self, json: &[u8]) -> Result<Vec<HierarchyEntry>>;

    // --- Provided methods ---

    /// Writes `script_py` beside the common helper module in a temporary
    /// directory, runs it in Blender, and returns its stdout.
    fn exec_temp_blender_script<S: AsRef<OsStr>>(
        &self,
        script_py: &Script,
        args: impl IntoIterator<Item = S>,
    ) -> Result<Vec<u8>> {
        let temp_dir = self.create_temp_dir()?;
        for script in [script_py, &COMMON_PY] {
            self.write_file(
                temp_dir.join(script.relative_file_path),
                script.content.as_bytes(),
            )?;
        }

        let output =
            self.exec_blender_script(&temp_dir, temp_dir.join(script_py.relative_file_path), args)?;
        self.remove_dir_all(&temp_dir)?;

        Ok(output)
    }

    /// Runs [`exec_temp_blender_script`](Self::exec_temp_blender_script) and
    /// forwards Blender's stdout.
    fn exec_temp_blender_script_with_stdout<S: AsRef<OsStr>>(
        &self,
        script_py: &Script,
        args: impl IntoIterator<Item = S>,
    ) -> Result<()> {
        let stdout = self.exec_temp_blender_script(script_py, args)?;
        self.write_stdout(&stdout)
    }
}
