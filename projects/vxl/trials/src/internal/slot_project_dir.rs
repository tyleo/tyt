use std::path::{Path, PathBuf};

/// The folder where Claude Code keeps the sessions it ran in `slot`, with every
/// character outside `[A-Za-z0-9]` of the slot's path turned to `-`.
pub fn slot_project_dir(home: &Path, slot: &Path) -> PathBuf {
    let name: String = slot
        .to_string_lossy()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();

    home.join(".claude/projects").join(name)
}

#[cfg(test)]
mod tests {
    use crate::slot_project_dir;
    use std::path::{Path, PathBuf};

    #[test]
    fn every_other_character_turns_to_a_dash() {
        assert_eq!(
            slot_project_dir(Path::new("/h"), Path::new("/h/voxel-trials/chess_set-2")),
            PathBuf::from("/h/.claude/projects/-h-voxel-trials-chess-set-2")
        );
    }
}
