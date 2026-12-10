// Internal API

mod add_command_to_crate;
mod crate_naming;
mod kebab_to_pascal_case;
mod kebab_to_snake_case;
mod lfs_hook;
mod pre_commit;
mod projects_dir;
mod scaffold_dependency_dirs;
mod separate_members;
mod templates;
mod workspace_crate_version;

pub(crate) use add_command_to_crate::*;
pub(crate) use crate_naming::*;
pub(crate) use kebab_to_pascal_case::*;
pub(crate) use kebab_to_snake_case::*;
pub(crate) use lfs_hook::*;
pub(crate) use pre_commit::*;
pub(crate) use projects_dir::*;
pub(crate) use scaffold_dependency_dirs::*;
pub(crate) use separate_members::*;
pub(crate) use templates::*;
pub(crate) use workspace_crate_version::*;

// Test support

#[cfg(test)]
mod nested_command_tests;
