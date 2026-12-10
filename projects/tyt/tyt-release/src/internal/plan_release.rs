use crate::{
    Dependencies, PlannedRelease, Result, cargo_metadata, crate_states, plan_bumps,
    repository_root, workspace_closure,
};

/// The release plan for the crates `named`, with the crates `patch` lists
/// taking patch bumps.
pub fn plan_release(
    dependencies: &impl Dependencies,
    named: &[String],
    patch: &[String],
) -> Result<PlannedRelease> {
    let root = repository_root(dependencies)?;
    let packages = cargo_metadata(dependencies, &root, true)?;
    let closure = workspace_closure(&packages, named)?;
    let states = crate_states(dependencies, &root, &closure)?;
    let bumps = plan_bumps(&packages, &states, named, patch)?;

    Ok(PlannedRelease {
        root,
        packages,
        bumps,
    })
}
