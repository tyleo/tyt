use std::time::SystemTime;

/// What sits at a path.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FileStat {
    /// Whether the path is a directory.
    pub is_dir: bool,

    /// Whether the path is a regular file.
    pub is_file: bool,

    /// Whether anyone may execute the path.
    pub is_executable: bool,

    /// The size in bytes.
    pub len: u64,

    /// When the contents last changed.
    pub modified: SystemTime,
}
