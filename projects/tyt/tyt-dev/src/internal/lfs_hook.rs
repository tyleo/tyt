use crate::{Dependencies, Error, Result, commands::GitHook};

/// Hands `hook` and its `args` over to Git LFS. Errors when `git-lfs` is
/// missing or the hook fails.
pub fn lfs_hook(dependencies: &impl Dependencies, hook: GitHook, args: &[String]) -> Result<()> {
    let name = hook.name();

    if !dependencies.on_path("git-lfs") {
        return Err(Error::Dev(format!(
            "this repository is configured for Git LFS but 'git-lfs' was not found on your \
             path. If you no longer wish to use Git LFS, delete the '{name}' file in .githooks."
        )));
    }

    let root = dependencies.workspace_root()?;
    let mut lfs_args = vec!["lfs", name];
    lfs_args.extend(args.iter().map(String::as_str));

    if !dependencies.run(&root, "git", &lfs_args)? {
        return Err(Error::Dev(format!("git lfs {name} failed")));
    }

    Ok(())
}
