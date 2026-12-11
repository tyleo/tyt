use std::path::{Component, Path};

/// The components of `path` with each `.` dropped and each `..` taking away
/// the component before it, without touching the filesystem.
pub fn lexical_components(path: &Path) -> Vec<Component<'_>> {
    let mut components = Vec::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}

            Component::ParentDir => {
                if matches!(components.last(), Some(Component::Normal(_))) {
                    components.pop();
                }
            }

            _ => components.push(component),
        }
    }
    components
}
