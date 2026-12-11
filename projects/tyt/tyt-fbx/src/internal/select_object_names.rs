use crate::{
    Dependencies, Error, FBX_HIERARCHY_JSON_PY, Result, extract_json, match_hierarchy_paths,
};
use std::{
    io::{Error as IOError, ErrorKind},
    path::Path,
};

/// Reads `input_fbx`'s hierarchy from Blender and returns the names of the
/// objects whose paths match `patterns`. Errors when nothing matches.
pub fn select_object_names(
    dependencies: &impl Dependencies,
    input_fbx: &Path,
    patterns: &[String],
) -> Result<Vec<String>> {
    let stdout = dependencies.exec_temp_blender_script(&FBX_HIERARCHY_JSON_PY, [input_fbx])?;
    let json = extract_json(&stdout, b'[', b']')?;
    let entries = dependencies.parse_hierarchy_payloads_json(json)?;

    let paths: Vec<&str> = entries.iter().map(|entry| entry.path.as_str()).collect();
    let matched = match_hierarchy_paths(dependencies, patterns, &paths)?;

    let names: Vec<String> = entries
        .into_iter()
        .zip(matched)
        .filter_map(|(entry, matched)| matched.then_some(entry.name))
        .collect();

    if names.is_empty() {
        return Err(Error::IO(IOError::new(
            ErrorKind::NotFound,
            format!("no object matched any of: {}", patterns.join(", ")),
        )));
    }

    Ok(names)
}
