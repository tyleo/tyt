use crate::{MeshOutput, MeshRequest, MeshTask, Result, TaskFileHead, TaskKind, TextureRequest};
use std::path::{Path, PathBuf};

/// Dependencies for this crate's operations.
pub trait Dependencies {
    /// Loads the Meshy API key from the `meshy` section of `.tytusrconfig`, or
    /// errors with `ApiKeyNotConfigured` if it is not set.
    fn meshy_api_key(&self) -> Result<String>;

    /// Returns the current working directory.
    fn current_dir(&self) -> Result<PathBuf>;

    /// Reads a UTF-8 text file (e.g. a `--texture-prompt-file`).
    fn read_text(&self, path: &Path) -> Result<String>;

    /// Reads the `taskId` from a source `*.meshy.mesh.json` task file.
    fn read_input_task_id(&self, path: &Path) -> Result<String>;

    /// Reads the head (`taskId`, `taskKind`, and verbatim `payload.input`) of a
    /// task file, for polling and rewriting it in place. Errors on a `taskKind`
    /// this crate does not know.
    fn read_task_file(&self, path: &Path) -> Result<TaskFileHead>;

    /// Creates an image-to-3D task and returns the head of its task file.
    fn create_task(&self, api_key: &str, request: &MeshRequest) -> Result<TaskFileHead>;

    /// Creates a retexture task and returns the head of its task file.
    fn create_texture_task(&self, api_key: &str, request: &TextureRequest) -> Result<TaskFileHead>;

    /// Retrieves a task of the given kind by id.
    fn get_task(&self, api_key: &str, kind: TaskKind, task_id: &str) -> Result<MeshTask>;

    /// Downloads the bytes at a (pre-signed) URL.
    fn download(&self, url: &str) -> Result<Vec<u8>>;

    /// Renders an image file inline in the terminal.
    fn display_image_in_terminal(&self, path: &Path) -> Result<()>;

    /// Renders the image files inline as a single `columns`-wide grid, scaled so
    /// its width spans `side_percent` percent of the terminal's shorter side.
    fn display_images_in_grid(
        &self,
        paths: &[&Path],
        columns: u32,
        side_percent: u32,
    ) -> Result<()>;

    /// Writes raw bytes to a file atomically.
    fn write_file(&self, path: &Path, bytes: &[u8]) -> Result<()>;

    /// Writes a task file atomically from its head and its `payload.output`.
    fn write_task_file(&self, path: &Path, head: &TaskFileHead, output: &MeshOutput) -> Result<()>;

    /// Sleeps for the given number of seconds, between poll attempts.
    fn sleep(&self, seconds: u64) -> Result<()>;

    /// Writes bytes to stdout.
    fn write_stdout(&self, contents: &[u8]) -> Result<()>;
}
