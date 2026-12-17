use crate::{
    Dependencies, Error, Result, cli_value_parser,
    commands::{
        BuildVar, FontFlagParser, SdfDocBuildFont, SdfDocBuildProfile, document_font_path,
        load_sdf_doc_build_profile_set, run_sdfj_builder, sdfj_builder_libraries,
    },
    flag_or_profile,
};
use clap::{ArgAction, Parser};
use sdfj::SdfjFont;
use sdfj_builder::JavaScriptRuntime;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};
use ty_preferences::{ProfileMerge, ProfileOrigin, ProfileSet};

/// Records a TypeScript model as an `.sdfj` document.
#[derive(Clone, Debug, Parser)]
#[command(name = "build")]
pub struct SdfDocBuild {
    /// The input TypeScript SDF script.
    #[arg(value_name = "script")]
    script: PathBuf,

    /// The output `.sdfj` or `.sdfjz` document to write. Defaults to the
    /// script's path with an `.sdfj` extension. An `.sdfjz` path writes the
    /// document zipped.
    #[arg(value_name = "output")]
    output: Option<PathBuf>,

    /// A library the model reads through `lib` and `mat`. The flag replaces the
    /// profile's `libraries`. vxl defines `materials`, and each `.vxlconfig`
    /// can define more at `sdfDoc.build.libraries`. Repeatable; a later library
    /// wins a name.
    #[arg(value_name = "library", long)]
    library: Vec<String>,

    /// Sets the font a model's `text` reads as `name`, as in `--font installed
    /// sign=Futura`. A `file` font takes a font file's path, and an
    /// `installed` font takes an installed face's family or full name. The
    /// flag replaces any profile's font of that name. Repeatable, once per
    /// name.
    #[arg(
        value_names = ["kind", "name=font"],
        long,
        num_args = 2,
        value_parser = FontFlagParser,
        hide_possible_values = true
    )]
    font: Vec<String>,

    /// Sets the build variable the model reads as `vars.<name>` to a JSON
    /// value. A string takes quotes, as in `wood='"oak"'`. The flag replaces
    /// any profile's variable of that name. Repeatable, once per name.
    #[arg(value_name = "name=value", long)]
    var: Vec<BuildVar>,

    /// Imports a profile's build variables, with those its bases and `varsFrom`
    /// imports bring. A variable that two of the `--profile` and `--vars-from`
    /// profiles set errors unless one imports the other. Repeatable.
    #[arg(value_name = "profile", long)]
    vars_from: Vec<String>,

    /// The runtime that runs the model, which has to be installed. Defaults to
    /// `node`.
    #[arg(
        value_name = "runtime",
        long,
        value_parser = cli_value_parser::<JavaScriptRuntime>()
    )]
    runtime: Option<JavaScriptRuntime>,

    /// Writes one entry per distinct entry text, so a value the model builds
    /// twice reads once. A material made with `intern: false` keeps its own
    /// entry. `--intern false` writes an entry per value instead. Defaults to
    /// `true`.
    #[arg(
        value_name = "intern",
        long,
        num_args = 0..=1,
        default_missing_value = "true",
        action = ArgAction::Set
    )]
    intern: Option<bool>,

    /// Applies saved build flags. A flag given here overrides the element it
    /// mirrors. The profiles come from each `.vxlconfig`'s
    /// `sdfDoc.build.profiles`, and `vxl profile sdf-doc build list` lists
    /// them.
    #[arg(value_name = "profile", long)]
    profile: Option<String>,
}

impl SdfDocBuild {
    /// Runs the command.
    pub fn execute(self, dependencies: impl Dependencies) -> Result<()> {
        let profiles = if self.profile.is_some() || !self.vars_from.is_empty() {
            load_sdf_doc_build_profile_set(&dependencies)?
        } else {
            ProfileSet::layered(BTreeMap::new(), [])
        };

        let (profile, font_dirs) = self.merged_profile(&profiles)?;

        let cwd = dependencies.resolve_prefs_paths()?.cwd;
        let (origin, libraries) = self.libraries(&profile);
        let libraries =
            sdfj_builder_libraries(&dependencies, origin, libraries, &self.document_dir(&cwd))?;
        let fonts = self.fonts(&profile, &font_dirs, &cwd)?;
        let fonts = serde_json::to_vec(&fonts).expect("fonts serialize");
        let vars = serde_json::to_vec(&self.vars(&profiles)?).expect("JSON values serialize");

        run_sdfj_builder(
            &dependencies,
            self.runtime(&profile),
            &self.script,
            &self.output(),
            &libraries,
            &fonts,
            &vars,
            self.intern(&profile),
        )
    }

    /// The `--profile` merged with its bases, beside the directory of the
    /// `.vxlconfig` holding the profile that sets each font. Without
    /// `--profile`, the empty profile.
    fn merged_profile<'p>(
        &self,
        profiles: &'p ProfileSet<SdfDocBuildProfile>,
    ) -> Result<(SdfDocBuildProfile, BTreeMap<String, &'p Path>)> {
        let mut merged = SdfDocBuildProfile::default();
        let mut font_dirs = BTreeMap::new();

        let Some(name) = &self.profile else {
            return Ok((merged, font_dirs));
        };

        let mut merge = ProfileMerge::new(profiles);

        for (landed, profile) in merge.land("--profile", name, None)? {
            let (origin, _) = (profiles)
                .get_with_origin("--profile", &landed)
                .expect("a landed profile is defined");
            let ProfileOrigin::File(config) = origin else {
                unreachable!("vxl ships no build profiles");
            };
            let dir = config.parent().expect("a `.vxlconfig` sits in a directory");

            for (font_name, font) in &profile.fonts {
                if merge.claim(None, &landed, format!("fonts key `{font_name}`")) {
                    merged.fonts.insert(font_name.clone(), font.clone());
                    font_dirs.insert(font_name.clone(), dir);
                }
            }

            merge.overlay(None, &landed, "intern", &profile.intern, &mut merged.intern);
            merge.overlay(
                None,
                &landed,
                "libraries",
                &profile.libraries,
                &mut merged.libraries,
            );
            merge.overlay(
                None,
                &landed,
                "runtime",
                &profile.runtime,
                &mut merged.runtime,
            );
        }

        merge.finish()?;

        Ok((merged, font_dirs))
    }

    /// The setting that lists the build's libraries, and the libraries it lists.
    fn libraries<'a>(&'a self, profile: &'a SdfDocBuildProfile) -> (&'static str, &'a [String]) {
        if self.library.is_empty() {
            (
                "the profile's `libraries`",
                profile.libraries.as_deref().unwrap_or_default(),
            )
        } else {
            ("--library", &self.library)
        }
    }

    /// The document's `fonts` entries in name order, with each file path
    /// relative to the output's directory. A profile's path resolves against
    /// its directory in `font_dirs` and a flag's against `cwd`.
    fn fonts(
        &self,
        profile: &SdfDocBuildProfile,
        font_dirs: &BTreeMap<String, &Path>,
        cwd: &Path,
    ) -> Result<Vec<SdfjFont>> {
        let document_dir = self.document_dir(cwd);

        let mut fonts = BTreeMap::new();
        for (name, font) in &profile.fonts {
            let dir = font_dirs
                .get(name)
                .expect("the merge records the directory of each font it keeps");
            let font = sdfj_font(name, font, dir, &document_dir)?;
            fonts.insert(name.as_str(), font);
        }

        let mut flagged = BTreeSet::new();
        for values in self.font.chunks_exact(2) {
            let [kind, entry] = values else {
                unreachable!("--font takes two values");
            };
            let Some((name, font)) = entry.split_once('=') else {
                return Err(Error::usage(format!(
                    "--font takes `<name>=<font>`, not `{entry}`"
                )));
            };
            if name.is_empty() {
                return Err(Error::usage(format!(
                    "--font `{entry}` has no name before the `=`"
                )));
            }

            let font = match kind.as_str() {
                "file" => SdfDocBuildFont::File { path: font.into() },

                "installed" => SdfDocBuildFont::Installed {
                    font: font.to_owned(),
                },

                _ => {
                    return Err(Error::usage(format!(
                        "--font takes the kind `file` or `installed`, not `{kind}`"
                    )));
                }
            };

            if !flagged.insert(name) {
                return Err(Error::usage(format!("--font sets `{name}` twice")));
            }
            fonts.insert(name, sdfj_font(name, &font, cwd, &document_dir)?);
        }

        Ok(fonts.into_values().collect())
    }

    /// The build variables: the variables `--profile` and each `--vars-from`
    /// bring, each `--var` replacing the variable of its name.
    fn vars(&self, profiles: &ProfileSet<SdfDocBuildProfile>) -> Result<BTreeMap<String, Value>> {
        for (position, name) in (0..).zip(&self.vars_from) {
            if self.vars_from[..position].contains(name) {
                return Err(Error::usage(format!("--vars-from lists `{name}` twice")));
            }
        }

        let part = Some("varsFrom");
        let mut merge = ProfileMerge::new(profiles);
        let mut vars = BTreeMap::new();

        let roots = (self.profile.iter().map(|name| ("--profile", name)))
            .chain(self.vars_from.iter().map(|name| ("--vars-from", name)));

        for (origin, name) in roots {
            for (landed, profile) in merge.land(origin, name, part)? {
                for (var, value) in &profile.vars {
                    if merge.claim(part, &landed, format!("vars key `{var}`")) {
                        vars.insert(var.clone(), value.clone());
                    }
                }
            }
        }

        merge.finish()?;

        let mut flagged = BTreeSet::new();
        for var in &self.var {
            if !flagged.insert(&var.name) {
                return Err(Error::usage(format!("--var sets `{}` twice", var.name)));
            }
            vars.insert(var.name.clone(), var.value.clone());
        }
        Ok(vars)
    }

    fn runtime(&self, profile: &SdfDocBuildProfile) -> JavaScriptRuntime {
        flag_or_profile(self.runtime, profile.runtime, JavaScriptRuntime::Node)
    }

    fn intern(&self, profile: &SdfDocBuildProfile) -> bool {
        self.intern.or(profile.intern).unwrap_or(true)
    }

    /// The absolute directory of the output document.
    fn document_dir(&self, cwd: &Path) -> PathBuf {
        let output = cwd.join(self.output());
        let dir = output.parent().expect("the output path holds a file name");
        dir.to_owned()
    }

    fn output(&self) -> PathBuf {
        self.output
            .clone()
            .unwrap_or_else(|| self.script.with_extension("sdfj"))
    }
}

/// The `fonts` entry `name` takes for `font`, whose relative file path resolves
/// against `base` and lands relative to `document_dir`.
fn sdfj_font(
    name: &str,
    font: &SdfDocBuildFont,
    base: &Path,
    document_dir: &Path,
) -> Result<SdfjFont> {
    Ok(match font {
        SdfDocBuildFont::File { path } => SdfjFont::File {
            name: name.to_owned(),
            path: document_font_path(name, path, base, document_dir)?,
        },

        SdfDocBuildFont::Installed { font } => SdfjFont::Installed {
            name: name.to_owned(),
            font: font.clone(),
        },
    })
}

#[cfg(test)]
mod tests {
    use crate::{
        commands::{SdfDocBuild, SdfDocBuildProfile},
        profile_set_from_json,
    };
    use clap::Parser;
    use sdfj::SdfjFont;
    use serde_json::json;
    use std::{
        collections::BTreeMap,
        path::{Path, PathBuf},
    };
    use ty_preferences::ProfileSet;

    fn build(flags: &str) -> SdfDocBuild {
        let argv = format!("build chair.ts {flags}");
        SdfDocBuild::try_parse_from(argv.split_whitespace()).unwrap()
    }

    fn profiles() -> ProfileSet<SdfDocBuildProfile> {
        profile_set_from_json(&[
            ("table", r#"{ "vars": { "height": 0.75, "legs": 4 } }"#),
            (
                "tall",
                r#"{ "varsFrom": ["table"], "vars": { "height": 1.1 } }"#,
            ),
            ("oak", r#"{ "vars": { "wood": "oak" } }"#),
            (
                "short-oak",
                r#"{ "vars": { "height": 0.5, "legs": 3, "wood": "oak" } }"#,
            ),
        ])
    }

    #[test]
    fn a_var_flag_replaces_the_profiles_var_by_name() {
        let vars = build("--profile tall --vars-from oak --var wood=\"pine\"")
            .vars(&profiles())
            .unwrap();

        assert_eq!(
            vars,
            BTreeMap::from([
                ("height".to_owned(), json!(1.1)),
                ("legs".to_owned(), json!(4)),
                ("wood".to_owned(), json!("pine")),
            ])
        );
    }

    #[test]
    fn an_importer_s_var_wins_in_either_flag_order() {
        for flags in [
            "--profile tall --vars-from table",
            "--profile table --vars-from tall",
        ] {
            let vars = build(flags).vars(&profiles()).unwrap();

            assert_eq!(vars["height"], json!(1.1), "{flags}");
        }

        let error = build("--profile tall --vars-from short-oak")
            .vars(&profiles())
            .unwrap_err();
        assert_eq!(
            error.to_string(),
            "error: the profiles `tall` and `short-oak` both set vars key `height`, and \
             neither imports the other\n"
        );
    }

    #[test]
    fn a_name_flagged_twice_errors() {
        for (flags, message) in [
            ("--var legs=3 --var legs=4", "--var sets `legs` twice"),
            (
                "--vars-from table --vars-from table",
                "--vars-from lists `table` twice",
            ),
        ] {
            let error = build(flags).vars(&profiles()).unwrap_err();
            assert_eq!(error.to_string(), format!("error: {message}\n"));
        }
    }

    /// A profile holding a font file and an installed font.
    fn font_profile() -> SdfDocBuildProfile {
        serde_json::from_str(
            r#"{ "fonts": {
                "label": { "kind": "file", "path": "fonts/plex.otf" },
                "sign": { "kind": "installed", "font": "Futura" }
            } }"#,
        )
        .unwrap()
    }

    /// `font_profile`'s fonts, each beside the directory `/repo`.
    fn font_dirs() -> BTreeMap<String, &'static Path> {
        ["label", "sign"]
            .map(|name| (name.to_owned(), Path::new("/repo")))
            .into()
    }

    fn file(name: &str, path: &str) -> SdfjFont {
        SdfjFont::File {
            name: name.to_owned(),
            path: path.to_owned(),
        }
    }

    fn installed(name: &str, font: &str) -> SdfjFont {
        SdfjFont::Installed {
            name: name.to_owned(),
            font: font.to_owned(),
        }
    }

    #[test]
    fn a_font_flag_replaces_the_profile_s_font_by_name() {
        let fonts = build("--font installed label=Menlo")
            .fonts(&font_profile(), &font_dirs(), Path::new("/repo"))
            .unwrap();

        assert_eq!(
            fonts,
            [installed("label", "Menlo"), installed("sign", "Futura")]
        );
    }

    #[test]
    fn a_relative_font_file_lands_relative_to_the_output_s_directory() {
        let fonts = build(
            "out/sign.sdfj --font file small=../shared/./stix.otf \
             --font file system=/fonts/plex.otf",
        )
        .fonts(&font_profile(), &font_dirs(), Path::new("/repo/models"))
        .unwrap();

        assert_eq!(
            fonts,
            [
                file("label", "../../fonts/plex.otf"),
                installed("sign", "Futura"),
                file("small", "../../shared/stix.otf"),
                file("system", "/fonts/plex.otf"),
            ]
        );
    }

    #[test]
    fn a_base_s_font_resolves_beside_the_vxlconfig_holding_the_base() {
        let layer = |path: &str, name: &str, json: &str| {
            (
                PathBuf::from(path),
                BTreeMap::from([(name.to_owned(), serde_json::from_str(json).unwrap())]),
            )
        };
        let profiles = ProfileSet::layered(
            BTreeMap::new(),
            [
                layer(
                    "/home/.vxlconfig",
                    "plex",
                    r#"{ "fonts": { "label": { "kind": "file", "path": "fonts/plex.otf" } } }"#,
                ),
                layer(
                    "/repo/.vxlconfig",
                    "sign",
                    r#"{ "basedOn": ["plex"], "fonts": { "sign": { "kind": "file", "path": "stix.otf" } } }"#,
                ),
            ],
        );
        let build = build("--profile sign");

        let (profile, font_dirs) = build.merged_profile(&profiles).unwrap();
        let fonts = build
            .fonts(&profile, &font_dirs, Path::new("/repo"))
            .unwrap();

        assert_eq!(
            fonts,
            [
                file("label", "../home/fonts/plex.otf"),
                file("sign", "stix.otf")
            ]
        );
    }

    #[test]
    fn a_font_flag_without_a_kind_or_a_name_errors() {
        for (flags, message) in [
            (
                "--font system sign=Futura",
                "--font takes the kind `file` or `installed`, not `system`",
            ),
            (
                "--font installed Futura",
                "--font takes `<name>=<font>`, not `Futura`",
            ),
            (
                "--font installed =Futura",
                "--font `=Futura` has no name before the `=`",
            ),
            (
                "--font installed sign=Futura --font file sign=futura.otf",
                "--font sets `sign` twice",
            ),
        ] {
            let error = build(flags)
                .fonts(&font_profile(), &font_dirs(), Path::new("/repo"))
                .unwrap_err();
            assert_eq!(error.to_string(), format!("error: {message}\n"));
        }
    }
}
