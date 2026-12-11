//! End-to-end tests for `add_command_to_crate` against a throwaway crate on a
//! temp directory, covering command groups nested one and two levels deep.

use crate::{
    DependenciesImpl, Error, Result, add_command_to_crate, commands::CreateCommand,
    kebab_to_pascal_case, tyt_enum_template_empty,
};
use std::{
    env, fs,
    path::PathBuf,
    process,
    sync::atomic::{AtomicU64, Ordering},
};

/// A temp workspace holding one scaffolded standalone crate, removed on drop.
struct Fixture {
    root: PathBuf,

    dir: Option<&'static str>,

    suffix: String,
}

impl Fixture {
    /// Scaffolds `projects/utilities/{suffix}` with an empty root command enum
    /// and an empty `commands/mod.rs`, ready for commands to be added.
    fn new(suffix: &str) -> Self {
        Self::scaffold(Some("utilities"), suffix)
    }

    /// Scaffolds `projects/{suffix}` directly under `projects/`, with no group
    /// directory, and leaves `--dir` for the scaffolder to infer.
    fn flat(suffix: &str) -> Self {
        Self::scaffold(None, suffix)
    }

    fn scaffold(dir: Option<&'static str>, suffix: &str) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let unique = COUNTER.fetch_add(1, Ordering::Relaxed);
        let root = env::temp_dir().join(format!("tyt-dev-test-{}-{unique}", process::id()));

        let fixture = Self {
            root,
            dir,
            suffix: suffix.to_string(),
        };
        let src = fixture.src();
        fs::create_dir_all(src.join("commands")).unwrap();
        let root_enum = tyt_enum_template_empty(&kebab_to_pascal_case(suffix), "Demo commands.");
        fs::write(src.join(format!("{suffix}.rs")), root_enum).unwrap();
        fs::write(src.join("commands/mod.rs"), "").unwrap();
        fixture
    }

    /// Adds a command under `groups` (kebab segments) with the given leaf name
    /// and CLI command.
    fn add(&self, name: &str, command: &str, groups: &[&str]) -> Result<String> {
        let mut parents = vec![self.suffix.clone()];
        parents.extend(groups.iter().map(|group| group.to_string()));
        let cmd = CreateCommand {
            name: name.to_string(),
            command: command.to_string(),
            description: format!("The {command} command."),
            parent: parents.clone(),
            dir: self.dir.map(String::from),
            prefix: Some(false),
        };
        add_command_to_crate(
            &cmd,
            &DependenciesImpl,
            &self.root,
            &self.suffix,
            &parents[1..],
        )
    }

    fn src(&self) -> PathBuf {
        self.root
            .join("projects")
            .join(self.dir.unwrap_or_default())
            .join(&self.suffix)
            .join("src")
    }

    fn read(&self, relative: &str) -> String {
        fs::read_to_string(self.src().join(relative))
            .unwrap_or_else(|_| panic!("missing file: {relative}"))
    }

    fn exists(&self, relative: &str) -> bool {
        self.src().join(relative).exists()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn adds_a_command_one_group_deep() {
    let fixture = Fixture::new("demo");
    fixture.add("Show", "show", &["hierarchy"]).unwrap();

    // The group became a directory with its own mod.rs and enum.
    assert!(fixture.exists("commands/hierarchy/mod.rs"));
    assert!(fixture.exists("commands/hierarchy/hierarchy_command.rs"));
    assert!(fixture.exists("commands/hierarchy/hierarchy_show.rs"));

    // The crate root registers the group directory and holds its enum in a
    // documented subcommand variant.
    let root_mod = fixture.read("commands/mod.rs");
    assert!(root_mod.contains("mod hierarchy;"));
    assert!(root_mod.contains("pub use hierarchy::*;"));
    let root_enum = fixture.read("demo.rs");
    assert!(root_enum.contains("use crate::{Dependencies, Result, commands::{HierarchyCommand}};"));
    assert!(root_enum.contains(
        "    /// Groups the `hierarchy` commands.\n    #[command(name = \"hierarchy\", subcommand)]\n    Hierarchy(HierarchyCommand),\n"
    ));
    assert!(root_enum.contains("Demo::Hierarchy(hierarchy) => hierarchy.execute"));

    // The group's own mod.rs registers its enum and the new leaf.
    let group_mod = fixture.read("commands/hierarchy/mod.rs");
    assert!(group_mod.contains("mod hierarchy_command;"));
    assert!(group_mod.contains("mod hierarchy_show;"));

    // The leaf is wired into the group's enum with its bare CLI name.
    let group_enum = fixture.read("commands/hierarchy/hierarchy_command.rs");
    assert!(group_enum.contains("use crate::{Dependencies, Result, commands::{HierarchyShow}};"));
    assert!(group_enum.contains("#[command(name = \"show\")]\n    HierarchyShow(HierarchyShow),"));
    assert!(group_enum.contains("HierarchyCommand::HierarchyShow(show) => show.execute"));
}

#[test]
fn adds_a_command_two_groups_deep() {
    let fixture = Fixture::new("demo");
    fixture
        .add("Camera", "camera", &["alpha", "bravo"])
        .unwrap();

    // Directories nest, and each directory and file keeps the ancestor-prefixed
    // name.
    assert!(fixture.exists("commands/alpha/alpha_command.rs"));
    assert!(fixture.exists("commands/alpha/alpha_bravo/alpha_bravo_command.rs"));
    assert!(fixture.exists("commands/alpha/alpha_bravo/alpha_bravo_camera.rs"));

    // The outer group registers the inner group dir by its prefixed name.
    let alpha_mod = fixture.read("commands/alpha/mod.rs");
    assert!(alpha_mod.contains("mod alpha_bravo;"));
    assert!(alpha_mod.contains("pub use alpha_bravo::*;"));

    let bravo_mod = fixture.read("commands/alpha/alpha_bravo/mod.rs");
    assert!(bravo_mod.contains("mod alpha_bravo_command;"));
    assert!(bravo_mod.contains("mod alpha_bravo_camera;"));

    // Each level's enum is wired: root <- Alpha, alpha <- AlphaBravo,
    // bravo <- leaf.
    assert!(fixture.read("demo.rs").contains("Alpha(AlphaCommand),"));
    assert!(
        fixture
            .read("commands/alpha/alpha_command.rs")
            .contains("AlphaBravo(AlphaBravoCommand),")
    );
    assert!(
        fixture
            .read("commands/alpha/alpha_bravo/alpha_bravo_command.rs")
            .contains("AlphaBravoCamera(AlphaBravoCamera),")
    );
}

#[test]
fn a_second_command_reuses_an_existing_group() {
    let fixture = Fixture::new("demo");
    fixture.add("List", "list", &["palette"]).unwrap();
    fixture.add("Show", "show", &["palette"]).unwrap();

    // The group is not recreated or duplicated; both leaves are registered and
    // wired in sorted order.
    let group_mod = fixture.read("commands/palette/mod.rs");
    assert_eq!(group_mod.matches("mod palette_command;").count(), 1);
    assert!(group_mod.contains("mod palette_list;"));
    assert!(group_mod.contains("mod palette_show;"));

    let group_enum = fixture.read("commands/palette/palette_command.rs");
    assert!(
        group_enum
            .contains("use crate::{Dependencies, Result, commands::{PaletteList, PaletteShow}};")
    );
    let list = group_enum.find("PaletteList(PaletteList)").unwrap();
    let show = group_enum.find("PaletteShow(PaletteShow)").unwrap();
    assert!(list < show);

    // The crate root has the single `Palette` variant, added once.
    assert_eq!(
        fixture
            .read("demo.rs")
            .matches("Palette(PaletteCommand),")
            .count(),
        1
    );
}

#[test]
fn a_flat_command_with_no_groups_stays_a_single_file() {
    let fixture = Fixture::flat("demo");
    fixture.add("Run", "run", &[]).unwrap();

    assert!(fixture.exists("commands/run.rs"));
    assert!(!fixture.exists("commands/run/mod.rs"));
    let root_mod = fixture.read("commands/mod.rs");
    assert!(root_mod.contains("mod run;"));
    assert!(fixture.read("demo.rs").contains("Run(Run),"));
}

#[test]
fn refuses_to_convert_an_existing_leaf_into_a_group() {
    let fixture = Fixture::new("demo");
    // `edit` is a leaf command directly under the crate.
    fixture.add("Edit", "edit", &[]).unwrap();
    // Trying to nest under it should error rather than clobber the leaf.
    let result = fixture.add("Undo", "undo", &["edit"]);
    assert!(matches!(result, Err(Error::Dev(_))));
    // The leaf file is untouched and no group enum was created.
    assert!(fixture.exists("commands/edit.rs"));
    assert!(!fixture.exists("commands/edit/edit_command.rs"));
}
