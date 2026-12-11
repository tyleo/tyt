use crate::{C6X1_FACES, Dependencies, Result};

/// Appends the six `{base}-{face}.png` images left to right into the c6x1
/// strip `strip_path`.
pub fn append_faces(deps: &impl Dependencies, base: &str, strip_path: &str) -> Result<()> {
    let mut args: Vec<String> = C6X1_FACES
        .iter()
        .map(|face| format!("{base}-{face}.png"))
        .collect();
    args.extend(["+append".into(), strip_path.into()]);
    deps.exec_magick(args)?;
    Ok(())
}
