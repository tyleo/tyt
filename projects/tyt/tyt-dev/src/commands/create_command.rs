use crate::{
    CrateNaming, DEPENDENCIES_IMPL_RS_TEMPLATE, DEPENDENCIES_RS_TEMPLATE, Dependencies,
    ERROR_RS_TEMPLATE, Error, LICENSE_TEMPLATE, PROJECTS_DIR, RESULT_RS_TEMPLATE, Result,
    TY_CLAP_DIR, TYT_COMMON_DIR, TYT_INJECTION_DIR, add_command_to_crate, cargo_toml_template,
    insert_into_braces, insert_sorted_line, kebab_to_snake_case, lib_rs_template, main_rs_template,
    readme_template, separate_members, tyt_enum_template_empty, workspace_crate_version,
};
use clap::{ArgAction, Parser};
use std::path::{Path, PathBuf};

/// Scaffolds a new sub-crate or adds a command to an existing one.
///
/// Without `--parent`, creates a brand-new sub-crate with all boilerplate and
/// adds it to the workspace. By default the crate is named `tyt-<command>`,
/// placed at `projects/tyt/tyt-<command>`, and wired into the top-level `tyt`
/// binary. Pass `--dir` to place it under a different `projects/` group and
/// `--prefix false` to drop the `tyt-` name prefix, which produces a standalone
/// crate that is added to the workspace but not the `tyt` binary.
///
/// With `--parent`, adds a command to an existing sub-crate. The first
/// `--parent` is the crate suffix; repeat it to nest the command under parent
/// command groups, which are created on demand (e.g.
/// `--parent voxj --parent from` adds a command at `tyt voxj from <command>`).
/// Here `--dir` and `--prefix` are inferred from the existing crate when
/// omitted, and only needed to disambiguate same-named crates.
///
/// Each parent group is prepended to the new command's type and file name, so
/// `show` under `palette` becomes `PaletteShow` in `palette_show.rs` while its
/// CLI name stays `show`. This keeps same-named leaves under different groups
/// distinct.
#[derive(Clone, Debug, Parser)]
#[command(name = "create-command")]
pub struct CreateCommand {
    /// PascalCase type name (e.g. `FooBar`). Parent groups are prepended, so
    /// `Show` under `palette` lands as `PaletteShow`.
    #[arg(value_name = "name")]
    pub name: String,

    /// kebab-case CLI name (e.g. `foo-bar`).
    #[arg(value_name = "command")]
    pub command: String,

    /// Description for doc comments, `Cargo.toml`, and `README.md`.
    #[arg(value_name = "description")]
    pub description: String,

    /// Parent command path, from crate suffix inward (e.g. `fbx` for
    /// `tyt-fbx`). Repeatable; each repeat nests one group deeper (e.g.
    /// `-p voxj -p from`).
    #[arg(value_name = "parent", short, long)]
    pub parent: Vec<String>,

    /// Group directory under `projects/` to place the crate in (e.g.
    /// `vxl`). Defaults to `tyt` when creating; inferred from disk when
    /// adding with `--parent`.
    #[arg(value_name = "dir", long)]
    pub dir: Option<String>,

    /// Applies the `tyt-` crate and `Tyt` enum name prefix. `--prefix false`
    /// makes a standalone crate not wired into the `tyt` binary. Defaults to
    /// `true` when creating; inferred from disk when adding with `--parent`.
    #[arg(value_name = "prefix", long, action = ArgAction::Set)]
    pub prefix: Option<bool>,
}

impl CreateCommand {
    /// Creates the crate, or adds the command to its `--parent` crate.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        let root = dependencies.workspace_root()?;
        let message = match self.parent.split_first() {
            None => create_crate(&self, &dependencies, &root)?,

            Some((crate_suffix, groups)) => {
                add_command_to_crate(&self, &dependencies, &root, crate_suffix, groups)?
            }
        };
        dependencies.write_stdout(message.as_bytes())
    }
}

/// Workspace-relative group directory of the `tyt` binary crate, which lives at
/// `{TYT_PROJECT_DIR}/tyt`. Prefixed sub-crates are wired into that binary.
const TYT_PROJECT_DIR: &str = "projects/tyt";

/// Scaffolds a new sub-crate and wires it into the workspace, and into the
/// `tyt` binary when the crate carries the `tyt-` prefix. Returns the message
/// that reports it.
fn create_crate(cmd: &CreateCommand, deps: &impl Dependencies, root: &Path) -> Result<String> {
    let command = &cmd.command;
    let name = &cmd.name;
    let description = &cmd.description;
    let dir = cmd.dir.as_deref().unwrap_or("tyt");
    let prefix = cmd.prefix.unwrap_or(true);
    let naming = CrateNaming::new(prefix, command);
    let root_enum = naming.root_enum(name);
    let crate_dir = root.join(PROJECTS_DIR).join(dir).join(&naming.package);

    if crate_dir.exists() {
        return Err(Error::Dev(format!(
            "crate directory already exists: {}",
            crate_dir.display()
        )));
    }

    // Every read of the workspace, and every edit to its files, is worked out
    // before the first write, so a failure leaves the workspace untouched.
    let cargo_toml = cargo_toml_template(
        &naming.package,
        command,
        description,
        &workspace_crate_version(deps, root, TY_CLAP_DIR)?,
        &workspace_crate_version(deps, root, TYT_COMMON_DIR)?,
        &workspace_crate_version(deps, root, TYT_INJECTION_DIR)?,
    );
    let mut edits = vec![wire_workspace_cargo_toml(deps, root, dir, &naming.package)?];
    // Prefixed crates are tyt subcommands and are wired into the tyt binary so
    // `tyt {command}` runs them. Standalone (no-prefix) crates are left out.
    if prefix {
        edits.extend([
            wire_tyt_cargo_toml(deps, root, &naming.package)?,
            wire_tyt_dependencies(deps, root, command, name)?,
            wire_tyt_dependencies_impl(deps, root, command, name)?,
            wire_tyt_error(deps, root, command, name)?,
            wire_tyt_tyt_rs(deps, root, command, name)?,
        ]);
    }

    let src = crate_dir.join("src");
    let commands_dir = src.join("commands");
    deps.create_dir_all(&commands_dir)?;

    // 1. Cargo.toml
    deps.write(crate_dir.join("Cargo.toml"), &cargo_toml)?;

    // 2. LICENSE
    deps.write(crate_dir.join("LICENSE"), LICENSE_TEMPLATE)?;

    // 3. README.md
    deps.write(
        crate_dir.join("README.md"),
        &readme_template(&naming.package, name, description),
    )?;

    // 4. src/lib.rs
    deps.write(src.join("lib.rs"), &lib_rs_template(&naming.module))?;

    // 5. src/main.rs
    deps.write(
        src.join("main.rs"),
        &main_rs_template(&naming.module, &root_enum, command, description),
    )?;

    // 6. src/dependencies.rs
    deps.write(src.join("dependencies.rs"), DEPENDENCIES_RS_TEMPLATE)?;

    // 7. src/dependencies_impl.rs
    deps.write(
        src.join("dependencies_impl.rs"),
        DEPENDENCIES_IMPL_RS_TEMPLATE,
    )?;

    // 8. src/error.rs
    deps.write(src.join("error.rs"), ERROR_RS_TEMPLATE)?;

    // 9. src/result.rs
    deps.write(src.join("result.rs"), RESULT_RS_TEMPLATE)?;

    // 10. src/{module}.rs
    deps.write(
        src.join(format!("{}.rs", naming.module)),
        &tyt_enum_template_empty(&root_enum, description),
    )?;

    // 11. src/commands/mod.rs
    deps.write(commands_dir.join("mod.rs"), "")?;

    // Wire into existing files.
    for (path, contents) in edits {
        deps.write(path, &contents)?;
    }

    let location = format!("{}/{dir}/{}", PROJECTS_DIR, naming.package);
    let mut parent_flags = String::new();
    if dir != "tyt" {
        parent_flags.push_str(&format!(" --dir {dir}"));
    }
    if !prefix {
        parent_flags.push_str(" --prefix false");
    }
    let wiring = if prefix {
        format!("the workspace and the tyt binary as `tyt {command}`")
    } else {
        "the workspace".to_string()
    };
    Ok(format!(
        "Created {package} crate at {location} and wired it into {wiring}.\n\
         Next: add commands with `tyt dev create-command <Name> <command> <desc> --parent {command}{parent_flags}`\n",
        package = naming.package
    ))
}

/// The file at `path` with `edit` applied to its lines, ready to write back.
/// Errors when `edit` finds no place for what it inserts.
fn edit_lines(
    deps: &impl Dependencies,
    path: PathBuf,
    edit: impl FnOnce(&mut Vec<String>) -> Option<()>,
) -> Result<(PathBuf, String)> {
    let contents = deps.read_to_string(&path)?;
    let mut lines: Vec<String> = contents.lines().map(str::to_string).collect();
    edit(&mut lines)
        .ok_or_else(|| Error::Dev(format!("could not wire the crate into {}", path.display())))?;
    Ok((path, lines.join("\n") + "\n"))
}

/// The crate in a `use {crate}::...` line.
fn use_crate(line: &str) -> Option<&str> {
    line.strip_prefix("use ")?.split("::").next()
}

/// The name in a `type {name}...` line of a trait or impl.
fn type_name(line: &str) -> Option<&str> {
    line.trim().strip_prefix("type ")?.split([':', ' ']).next()
}

/// The name in an `fn {name}(...` line of a trait or impl.
fn fn_name(line: &str) -> Option<&str> {
    line.trim().strip_prefix("fn ")?.split('(').next()
}

/// The variant in a `{Variant}(...),` line of an enum.
fn variant_name(line: &str) -> Option<&str> {
    line.trim().strip_suffix("),")?.split('(').next()
}

/// Inserts `entry` at its sorted place among the lines whose crate path, as
/// `path` reads it, sits directly in `group`. A crate that starts a new group
/// gets a block of its own after the last line `path` reads.
fn insert_group_entry(
    lines: &mut Vec<String>,
    entry: &str,
    package: &str,
    group: &str,
    path: impl Fn(&str) -> Option<&str>,
) -> Option<()> {
    insert_sorted_line(lines, entry, package, |line| {
        path(line)?
            .strip_prefix(group)
            .filter(|peer| !peer.contains('/'))
    })
    .or_else(|| {
        let last = lines.iter().rposition(|line| path(line).is_some())?;
        lines.splice(last + 1..last + 1, [String::new(), entry.to_string()]);
        Some(())
    })
}

/// Adds the crate to the workspace `members` list and `[patch.crates-io]`
/// table, each at its sorted position among the crates of its group.
fn wire_workspace_cargo_toml(
    deps: &impl Dependencies,
    root: &Path,
    dir: &str,
    package: &str,
) -> Result<(PathBuf, String)> {
    let group = format!("{PROJECTS_DIR}/{dir}/");
    let member = format!("    \"{group}{package}\",");
    let patch = format!("{package} = {{ path = \"{group}{package}\" }}");

    edit_lines(deps, root.join("Cargo.toml"), |lines| {
        insert_group_entry(lines, &member, package, &group, |line| {
            line.trim().strip_prefix('"')?.strip_suffix("\",")
        })?;
        insert_group_entry(lines, &patch, package, &group, |line| {
            Some(line.strip_suffix("\" }")?.split_once(" = { path = \"")?.1)
        })
    })
}

/// Adds the crate to the `tyt` binary's dependencies and its `impl` feature.
fn wire_tyt_cargo_toml(
    deps: &impl Dependencies,
    root: &Path,
    package: &str,
) -> Result<(PathBuf, String)> {
    let dependency = format!("{package} = {{ version = \"0.1.0\" }}");
    let feature = format!("\"{package}/impl\"");
    let path = root.join(TYT_PROJECT_DIR).join("tyt/Cargo.toml");

    edit_lines(deps, path, |lines| {
        insert_sorted_line(lines, &dependency, package, |line| {
            Some(line.split_once(" = { version = ")?.0)
        })?;

        let features = lines.iter_mut().find(|line| line.starts_with("impl = ["))?;
        let mut entries: Vec<&str> = features
            .strip_prefix("impl = [")?
            .strip_suffix(']')?
            .split(", ")
            .filter(|entry| !entry.is_empty())
            .collect();
        entries.push(&feature);
        entries.sort();
        *features = format!("impl = [{}]", entries.join(", "));
        Some(())
    })
}

/// Adds the crate's associated type and accessor to the `tyt` binary's
/// `Dependencies` trait.
fn wire_tyt_dependencies(
    deps: &impl Dependencies,
    root: &Path,
    command: &str,
    name: &str,
) -> Result<(PathBuf, String)> {
    let snake = kebab_to_snake_case(command);
    let ty = format!("Tyt{name}Dependencies");
    let method = format!("tyt_{snake}_dependencies");
    let use_line = format!("use tyt_{snake}::Dependencies as {ty};");
    let type_line = format!("    type {ty}: {ty};");
    let method_line = format!("    fn {method}(&self) -> Self::{ty};");
    let path = root.join(TYT_PROJECT_DIR).join("tyt/src/dependencies.rs");

    edit_lines(deps, path, |lines| {
        insert_sorted_line(lines, &use_line, &format!("tyt_{snake}"), use_crate)?;
        insert_sorted_line(lines, &type_line, &ty, type_name)?;
        insert_sorted_line(lines, &method_line, &method, fn_name)?;
        separate_members(lines, |line| line.starts_with("pub trait Dependencies"));
        Some(())
    })
}

/// Adds the crate's associated type and accessor to the `tyt` binary's
/// `DependenciesImpl`.
fn wire_tyt_dependencies_impl(
    deps: &impl Dependencies,
    root: &Path,
    command: &str,
    name: &str,
) -> Result<(PathBuf, String)> {
    let snake = kebab_to_snake_case(command);
    let ty = format!("Tyt{name}Dependencies");
    let method = format!("tyt_{snake}_dependencies");
    let use_line = format!("use tyt_{snake}::DependenciesImpl as {ty}Impl;");
    let type_line = format!("    type {ty} = {ty}Impl;");
    let method_lines = [
        format!("    fn {method}(&self) -> Self::{ty} {{"),
        format!("        {ty}Impl"),
        "    }".to_string(),
    ];
    let header = |line: &str| line.starts_with("impl Dependencies for");
    let path = root
        .join(TYT_PROJECT_DIR)
        .join("tyt/src/dependencies_impl.rs");

    edit_lines(deps, path, |lines| {
        insert_sorted_line(lines, &use_line, &format!("tyt_{snake}"), use_crate)?;
        insert_sorted_line(lines, &type_line, &ty, type_name)?;
        insert_into_braces(lines, header, fn_name, &method, &method_lines)?;
        separate_members(lines, header);
        Some(())
    })
}

/// Adds the crate's error variant, its `Display` and `source` arms, and its
/// `From` impl to the `tyt` binary's `Error`.
fn wire_tyt_error(
    deps: &impl Dependencies,
    root: &Path,
    command: &str,
    name: &str,
) -> Result<(PathBuf, String)> {
    let snake = kebab_to_snake_case(command);
    let error = format!("{name}Error");
    let use_line = format!("use tyt_{snake}::Error as {error};");
    let variant = [format!("    {name}({error}),")];
    let display_arm = format!("            Error::{name}(e) => e.fmt(f),");
    let source_arm = format!("            Error::{name}(e) => Some(e),");
    let from_impl = [
        format!("impl From<{error}> for Error {{"),
        format!("    fn from(e: {error}) -> Self {{"),
        format!("        Error::{name}(e)"),
        "    }".to_string(),
        "}".to_string(),
    ];
    let header = |line: &str| line.starts_with("pub enum Error");
    let path = root.join(TYT_PROJECT_DIR).join("tyt/src/error.rs");

    edit_lines(deps, path, |lines| {
        insert_sorted_line(lines, &use_line, &format!("tyt_{snake}"), use_crate)?;
        insert_into_braces(lines, header, variant_name, name, &variant)?;
        separate_members(lines, header);
        insert_sorted_line(lines, &display_arm, name, |line| {
            line.trim()
                .strip_prefix("Error::")?
                .strip_suffix("(e) => e.fmt(f),")
        })?;
        insert_sorted_line(lines, &source_arm, name, |line| {
            line.trim()
                .strip_prefix("Error::")?
                .strip_suffix("(e) => Some(e),")
        })?;

        // The `From` impls are whole items ending the file, so a later one
        // takes the new impl above it and the end of the file takes it
        // otherwise.
        let later = lines.iter().position(|line| {
            line.strip_prefix("impl From<")
                .and_then(|rest| rest.strip_suffix("> for Error {"))
                .is_some_and(|peer| peer > error.as_str())
        });
        match later {
            Some(mut at) => {
                while lines[at - 1].starts_with("#[") {
                    at -= 1;
                }
                lines.splice(at..at, from_impl.into_iter().chain([String::new()]));
            }

            None => lines.extend([String::new()].into_iter().chain(from_impl)),
        }
        Some(())
    })
}

/// Adds the crate's subcommand variant and dispatch arm to the `tyt` binary's
/// root `Tyt` enum.
fn wire_tyt_tyt_rs(
    deps: &impl Dependencies,
    root: &Path,
    command: &str,
    name: &str,
) -> Result<(PathBuf, String)> {
    let snake = kebab_to_snake_case(command);
    let use_line = format!("use tyt_{snake}::Tyt{name};");
    let variant = [
        format!("    #[command(name = \"{command}\", subcommand)]"),
        format!("    {name}(Tyt{name}),"),
    ];
    let arm = format!(
        "            Tyt::{name}({snake}) => {snake}.execute(deps.tyt_{snake}_dependencies())?,"
    );
    let header = |line: &str| line.starts_with("pub enum Tyt");
    let path = root.join(TYT_PROJECT_DIR).join("tyt/src/tyt.rs");

    edit_lines(deps, path, |lines| {
        insert_sorted_line(lines, &use_line, &format!("tyt_{snake}"), use_crate)?;
        insert_into_braces(lines, header, variant_name, name, &variant)?;
        separate_members(lines, header);
        insert_sorted_line(lines, &arm, name, |line| {
            line.trim().strip_prefix("Tyt::")?.split('(').next()
        })
    })
}
