use crate::{ProfileError, ProfileOrigin};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
};

/// The profiles a command can apply, one namespace merged from the layers of
/// the cascade. Each name reads from the last layer supplying it, wholesale,
/// and remembers that layer as its origin.
#[derive(Clone, Debug)]
pub struct ProfileSet<P> {
    /// The layers in cascade order, the built-ins first.
    cascade: Vec<ProfileOrigin>,

    profiles: BTreeMap<String, (ProfileOrigin, P)>,
}

impl<P> ProfileSet<P> {
    /// The `built_ins` under `layers`, each a config file's path with its
    /// profiles.
    pub fn layered(
        built_ins: BTreeMap<String, P>,
        layers: impl IntoIterator<Item = (PathBuf, BTreeMap<String, P>)>,
    ) -> Self {
        let mut cascade = vec![ProfileOrigin::BuiltIn];

        let mut profiles: BTreeMap<_, _> = built_ins
            .into_iter()
            .map(|(name, profile)| (name, (ProfileOrigin::BuiltIn, profile)))
            .collect();

        for (path, layer) in layers {
            let origin = ProfileOrigin::File(path);

            profiles.extend(
                layer
                    .into_iter()
                    .map(|(name, profile)| (name, (origin.clone(), profile))),
            );

            cascade.push(origin);
        }

        ProfileSet { cascade, profiles }
    }

    /// Each origin supplying a name, in cascade order, with the profiles it
    /// supplies in name order. An origin every later layer overrode is
    /// absent.
    pub fn by_origin(&self) -> Vec<(&ProfileOrigin, Vec<(&str, &P)>)> {
        self.cascade
            .iter()
            .map(|origin| {
                let profiles = self
                    .profiles
                    .iter()
                    .filter(|(_, (supplier, _))| supplier == origin)
                    .map(|(name, (_, profile))| (name.as_str(), profile))
                    .collect::<Vec<_>>();

                (origin, profiles)
            })
            .filter(|(_, profiles)| !profiles.is_empty())
            .collect()
    }

    /// The profile `name`, which `origin` asks for.
    pub fn get(&self, origin: &str, name: &str) -> Result<&P, ProfileError> {
        Ok(self.get_with_origin(origin, name)?.1)
    }

    /// The profile `name`, which `origin` asks for, with the origin supplying
    /// it.
    pub fn get_with_origin(
        &self,
        origin: &str,
        name: &str,
    ) -> Result<(&ProfileOrigin, &P), ProfileError> {
        self.profiles
            .get(name)
            .map(|(supplier, profile)| (supplier, profile))
            .ok_or_else(|| ProfileError::Undefined {
                asked_by: origin.to_owned(),
                name: name.to_owned(),
                names: self.profiles.keys().cloned().collect(),
            })
    }

    /// The profile `name`, which `origin` asks for, after the profiles its
    /// `key` list imports, depth-first, each beside its name. A profile
    /// `landed` names is left out with its imports, and each one returned
    /// joins `landed`. An import cycle errors.
    pub fn import_order(
        &self,
        origin: &str,
        name: &str,
        key: &str,
        imports: fn(&P) -> &[String],
        landed: &mut BTreeSet<String>,
    ) -> Result<Vec<(String, &P)>, ProfileError> {
        let mut walk = ImportWalk {
            profiles: self,
            key,
            imports,
            landed,
            visiting: Vec::new(),
            order: Vec::new(),
        };

        walk.visit(origin, name)?;

        Ok(walk.order)
    }
}

/// The state of one `ProfileSet::import_order`.
struct ImportWalk<'p, 'w, P> {
    profiles: &'p ProfileSet<P>,

    key: &'w str,

    imports: fn(&P) -> &[String],

    landed: &'w mut BTreeSet<String>,

    /// The import chain the walk is inside, outermost first.
    visiting: Vec<String>,

    order: Vec<(String, &'p P)>,
}

impl<P> ImportWalk<'_, '_, P> {
    fn visit(&mut self, origin: &str, name: &str) -> Result<(), ProfileError> {
        if let Some(start) = self.visiting.iter().position(|visited| visited == name) {
            return Err(ProfileError::Cycle {
                name: name.to_owned(),
                key: self.key.to_owned(),
                chain: (self.visiting[start..].iter().cloned())
                    .chain([name.to_owned()])
                    .collect(),
            });
        }

        if self.landed.contains(name) {
            return Ok(());
        }

        let profile = self.profiles.get(origin, name)?;

        self.visiting.push(name.to_owned());

        for import in (self.imports)(profile) {
            self.visit(&format!("the profile `{name}`'s {}", self.key), import)?;
        }

        self.visiting.pop();
        self.landed.insert(name.to_owned());
        self.order.push((name.to_owned(), profile));

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::ProfileSet;
    use serde::de::DeserializeOwned;
    use std::{
        collections::{BTreeMap, BTreeSet},
        path::PathBuf,
    };

    /// A set holding the built-in profiles `entries`, each a name with its
    /// JSON.
    fn profile_set_from_json<P: DeserializeOwned>(entries: &[(&str, &str)]) -> ProfileSet<P> {
        ProfileSet::layered(
            (entries.iter())
                .map(|(name, json)| ((*name).to_owned(), serde_json::from_str(json).unwrap()))
                .collect(),
            [],
        )
    }

    /// The profiles `names`, each holding `text`.
    fn profiles(names: &[&str], text: &'static str) -> BTreeMap<String, &'static str> {
        names
            .iter()
            .map(|name| ((*name).to_owned(), text))
            .collect()
    }

    /// A layer at `path` holding the profile `name` as `text`.
    fn layer(
        path: &str,
        name: &str,
        text: &'static str,
    ) -> (PathBuf, BTreeMap<String, &'static str>) {
        (PathBuf::from(path), profiles(&[name], text))
    }

    #[test]
    fn a_later_layer_replaces_a_name_wholesale() {
        let profiles = ProfileSet::layered(
            profiles(&["pbr"], "built in"),
            [
                layer("/home/.toolconfig", "orm", "home"),
                layer("/repo/.toolconfig", "a", "repo"),
                layer("/repo/sub/.toolconfig", "orm", "sub"),
            ],
        );

        assert_eq!(*profiles.get("the test", "orm").unwrap(), "sub");
        assert_eq!(*profiles.get("the test", "a").unwrap(), "repo");
        assert_eq!(*profiles.get("the test", "pbr").unwrap(), "built in");
    }

    #[test]
    fn by_origin_runs_the_cascade_and_drops_an_overridden_layer() {
        let profiles = ProfileSet::layered(
            profiles(&["albedo", "pbr"], "built in"),
            [
                layer("/home/.toolconfig", "orm", "home"),
                layer("/repo/.toolconfig", "a", "repo"),
                layer("/repo/sub/.toolconfig", "orm", "sub"),
            ],
        );

        let groups: Vec<_> = profiles
            .by_origin()
            .into_iter()
            .map(|(origin, profiles)| (origin.to_string(), profiles))
            .collect();

        assert_eq!(
            groups,
            [
                (
                    "built in".to_owned(),
                    vec![("albedo", &"built in"), ("pbr", &"built in")]
                ),
                ("/repo/.toolconfig".to_owned(), vec![("a", &"repo")]),
                ("/repo/sub/.toolconfig".to_owned(), vec![("orm", &"sub")]),
            ]
        );
    }

    #[test]
    fn an_undefined_profile_errors_with_the_defined_ones() {
        let profiles = ProfileSet::layered(profiles(&["albedo", "orm"], "built in"), []);

        assert!(profiles.get("--profile", "orm").is_ok());

        let error = profiles.get("--profile", "metal").unwrap_err().to_string();
        assert!(error.contains("`metal`"), "{error}");
        assert!(error.contains("`albedo`, `orm`"), "{error}");
    }

    #[test]
    fn an_empty_set_says_no_profile_is_defined() {
        let profiles = ProfileSet::<()>::layered(BTreeMap::new(), []);

        let error = profiles.get("--profile", "pbr").unwrap_err().to_string();
        assert!(error.contains("No profile is defined"), "{error}");
    }

    #[test]
    fn imports_land_depth_first_and_each_profile_once() {
        // Each profile is its import list.
        let profiles = profile_set_from_json::<Vec<String>>(&[
            ("base", "[]"),
            ("emissive", "[]"),
            ("orm", r#"["base"]"#),
            ("pbr", r#"["orm", "base", "emissive"]"#),
            ("glass", r#"["pbr", "base"]"#),
        ]);
        let mut landed = BTreeSet::new();
        let mut order = |name| {
            profiles
                .import_order("--profile", name, "valuesFrom", Vec::as_slice, &mut landed)
                .unwrap()
                .into_iter()
                .map(|(name, _)| name)
                .collect::<Vec<_>>()
        };

        assert_eq!(order("pbr"), ["base", "orm", "emissive", "pbr"]);
        assert_eq!(order("glass"), ["glass"]);
        assert!(order("orm").is_empty());
    }

    #[test]
    fn an_import_cycle_and_an_undefined_import_error() {
        let profiles = profile_set_from_json::<Vec<String>>(&[
            ("top", r#"["a"]"#),
            ("a", r#"["b"]"#),
            ("b", r#"["a"]"#),
            ("lost", r#"["nowhere"]"#),
        ]);
        let error = |name| {
            profiles
                .import_order(
                    "--profile",
                    name,
                    "valuesFrom",
                    Vec::as_slice,
                    &mut BTreeSet::new(),
                )
                .unwrap_err()
                .to_string()
        };

        let cycle = error("top");
        assert!(
            cycle.contains("the profile `a`'s valuesFrom cycles: `a` imports `b` imports `a`"),
            "{cycle}"
        );

        let lost = error("lost");
        assert!(
            lost.contains("the profile `lost`'s valuesFrom asks for the profile `nowhere`"),
            "{lost}"
        );
    }
}
