use crate::{
    BenchLayer, BenchLayerCodec, BenchProfile, Error, ProfileOrigin, ProfileValue, Result,
    overlay_value,
};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};
use ty_preferences::{
    DependenciesImpl, DeserializePrefs, load_application_prefs, read_section, resolve_prefs_paths,
};

const FILE_NAME: &str = ".voxbenchconfig";

/// The profiles and stands the bench apps' command lines take: the
/// built-ins under the `.voxbenchconfig` layers. Each name reads wholesale
/// from the last layer that holds it.
#[derive(Clone, Debug)]
pub struct BenchConfig {
    /// The layers in cascade order, the built-ins first.
    origins: Vec<ProfileOrigin>,

    profiles: BTreeMap<String, (ProfileOrigin, BenchProfile)>,

    stands: BTreeMap<String, (ProfileOrigin, String)>,
}

impl BenchConfig {
    /// The built-ins under `layers`, each a `.voxbenchconfig`'s path with
    /// what it holds, in cascade order.
    pub fn layered(layers: impl IntoIterator<Item = (PathBuf, BenchLayer)>) -> Self {
        let built_in = (BenchLayerCodec
            .deserialize_prefs(include_bytes!("built_in_config.jsonc"), ""))
        .expect("the built-in config reads")
        .expect("the codec reads every file as a layer");

        let mut config = BenchConfig {
            origins: Vec::new(),
            profiles: BTreeMap::new(),
            stands: BTreeMap::new(),
        };

        config.push(ProfileOrigin::BuiltIn, built_in);

        for (path, layer) in layers {
            config.push(ProfileOrigin::File(path), layer);
        }

        config
    }

    /// Loads the built-ins under the `.voxbenchconfig` in the home
    /// directory, then each one from the working directory's git root down
    /// to the working directory. Errors if a file does not read or holds
    /// anything a layer does not.
    pub fn load() -> Result<Self> {
        let failed = |error: &dyn ToString| Error::Load {
            error: error.to_string(),
        };

        let paths = resolve_prefs_paths().map_err(|error| failed(&error))?;

        let layers =
            load_application_prefs(&DependenciesImpl, &BenchLayerCodec, &paths, FILE_NAME, "")
                .map_err(|error| failed(&error))?;

        Ok(Self::layered(
            layers
                .into_iter()
                .map(|layer| (layer.dir.join(FILE_NAME), layer.prefs)),
        ))
    }

    /// Loads the built-ins under the `.voxbenchconfig` in `dir`, where one
    /// is. Errors as [`load`](Self::load) does.
    pub fn load_dir(dir: &Path) -> Result<Self> {
        let path = dir.join(FILE_NAME);

        let layer =
            read_section(&DependenciesImpl, &BenchLayerCodec, &path, "").map_err(|error| {
                Error::Load {
                    error: format!("{}: {error}", path.display()),
                }
            })?;

        Ok(Self::layered(layer.map(|layer| (path, layer))))
    }

    /// Each layer that supplies a profile, in cascade order, with the
    /// profiles it supplies in name order.
    pub fn profiles(&self) -> Vec<(&ProfileOrigin, Vec<(&str, &BenchProfile)>)> {
        (self.origins.iter())
            .map(|origin| {
                let profiles: Vec<_> = (self.profiles.iter())
                    .filter(|(_, (supplier, _))| supplier == origin)
                    .map(|(name, (_, profile))| (name.as_str(), profile))
                    .collect();

                (origin, profiles)
            })
            .filter(|(_, profiles)| !profiles.is_empty())
            .collect()
    }

    /// The stands in name order, each with its text and the layer that
    /// supplies it.
    pub fn stands(&self) -> impl Iterator<Item = (&str, &str, &ProfileOrigin)> {
        (self.stands.iter()).map(|(name, (origin, text))| (name.as_str(), text.as_str(), origin))
    }

    /// The profile `name` and the layer that supplies it.
    pub fn profile(&self, name: &str) -> Option<(&ProfileOrigin, &BenchProfile)> {
        (self.profiles.get(name)).map(|(origin, profile)| (origin, profile))
    }

    /// The text of the stand `name`.
    pub fn stand(&self, name: &str) -> Option<&str> {
        (self.stands.get(name)).map(|(_, text)| text.as_str())
    }

    /// The values the profiles `names` set, each over those before it, in
    /// the order the values were first set. A profile's values go over
    /// those of the profiles it builds on. A value also goes over one whose
    /// key `excludes` says excludes its key. Errors if a profile or one it
    /// builds on is not defined, they build on each other in a cycle, or one
    /// sets two values that exclude each other.
    pub fn values(
        &self,
        names: &[&str],
        excludes: &dyn Fn(&str, &str) -> bool,
    ) -> Result<Vec<ProfileValue>> {
        let mut values = Vec::new();

        for name in names {
            self.collect(name, None, &mut Vec::new(), &mut values, excludes)?;
        }

        Ok(values)
    }

    /// The profiles and stands that the `.voxbenchconfig` files supply, as
    /// one layer. Returns `None` for no file.
    pub fn file_layer(&self) -> Option<BenchLayer> {
        let files = |origin: &ProfileOrigin| *origin != ProfileOrigin::BuiltIn;

        (self.origins.iter().any(files)).then(|| BenchLayer {
            profiles: (self.profiles.iter())
                .filter(|(_, (origin, _))| files(origin))
                .map(|(name, (_, profile))| (name.clone(), profile.clone()))
                .collect(),

            stands: (self.stands.iter())
                .filter(|(_, (origin, _))| files(origin))
                .map(|(name, (_, text))| (name.clone(), text.clone()))
                .collect(),
        })
    }

    fn push(&mut self, origin: ProfileOrigin, layer: BenchLayer) {
        (self.profiles).extend(
            (layer.profiles.into_iter()).map(|(name, profile)| (name, (origin.clone(), profile))),
        );

        (self.stands)
            .extend((layer.stands.into_iter()).map(|(name, text)| (name, (origin.clone(), text))));

        self.origins.push(origin);
    }

    /// Sets into `values` what the profile `name` sets, after what its bases
    /// set.
    ///
    /// # Arguments
    ///
    /// 1. `asked_by`: the profile that builds on `name`, or `None` where
    ///    the caller asks for it
    /// 2. `visiting`: the profiles the walk is inside, outermost first
    fn collect(
        &self,
        name: &str,
        asked_by: Option<&str>,
        visiting: &mut Vec<String>,
        values: &mut Vec<ProfileValue>,
        excludes: &dyn Fn(&str, &str) -> bool,
    ) -> Result<()> {
        if let Some(start) = visiting.iter().position(|visited| visited == name) {
            let mut chain = visiting[start..].to_vec();

            chain.push(name.to_owned());

            return Err(Error::ProfileCycle { chain });
        }

        let Some((_, profile)) = self.profiles.get(name) else {
            return Err(Error::NoProfile {
                name: name.to_owned(),
                asked_by: asked_by.map(str::to_owned),
                names: self.profiles.keys().cloned().collect(),
            });
        };

        visiting.push(name.to_owned());

        for base in &profile.based_on {
            self.collect(base, Some(name), visiting, values, excludes)?;
        }

        visiting.pop();

        let keys: Vec<_> = profile.values.keys().collect();

        for (index, a) in keys.iter().enumerate() {
            if let Some(b) = keys[index + 1..].iter().find(|b| excludes(a, b)) {
                return Err(Error::ExclusiveValues {
                    profile: name.to_owned(),
                    keys: [(*a).clone(), (*b).clone()],
                });
            }
        }

        for (key, value) in &profile.values {
            let set = ProfileValue {
                key: key.clone(),
                value: value.clone(),
                profile: name.to_owned(),
            };

            overlay_value(values, set, excludes);
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Whether `a` and `b` exclude each other, as `detail` and
    /// `detailBudget` do.
    fn excludes(a: &str, b: &str) -> bool {
        let mut keys = [a, b];

        keys.sort_unstable();
        keys == ["detail", "detailBudget"]
    }

    /// Whether `a` and `b` exclude each other, which no keys do.
    fn none(_: &str, _: &str) -> bool {
        false
    }

    /// The built-ins under one layer of `json`.
    fn config(json: &str) -> BenchConfig {
        let layer = BenchLayerCodec
            .deserialize_prefs(json.as_bytes(), "")
            .unwrap()
            .unwrap();

        BenchConfig::layered([(PathBuf::from("/repo/.voxbenchconfig"), layer)])
    }

    /// The keys and values `values` holds, each with its profile.
    fn pairs(values: &[ProfileValue]) -> Vec<(&str, serde_json::Value, &str)> {
        (values.iter())
            .map(|value| {
                (
                    value.key.as_str(),
                    value.value.clone(),
                    value.profile.as_str(),
                )
            })
            .collect()
    }

    #[test]
    fn the_built_ins_read() {
        let config = BenchConfig::layered([]);

        assert!(config.profile("quest-gallery").is_some());
        assert!(config.values(&["quest-gallery"], &none).is_ok());
    }

    #[test]
    fn later_bases_and_the_profile_go_over_earlier_ones() {
        let config = config(
            r#"{ "profiles": {
                "a": { "detail": 1, "scale": 0.5 },
                "b": { "detail": 2, "insets": true },
                "c": { "basedOn": ["a", "b"], "scale": 0.8 }
            } }"#,
        );

        assert_eq!(
            pairs(&config.values(&["c"], &none).unwrap()),
            [
                ("detail", json!(2), "b"),
                ("scale", json!(0.8), "c"),
                ("insets", json!(true), "b"),
            ]
        );
    }

    #[test]
    fn a_value_goes_over_one_whose_option_it_excludes() {
        let config = config(
            r#"{ "profiles": {
                "budget": { "detailBudget": [1, 1.4, 3], "scale": 0.5 },
                "held": { "basedOn": ["budget"], "detail": 2 },
                "both": { "detail": 2, "detailBudget": [1, 1.4, 3] }
            } }"#,
        );

        assert_eq!(
            pairs(&config.values(&["held"], &excludes).unwrap()),
            [
                ("scale", json!(0.5), "budget"),
                ("detail", json!(2), "held")
            ]
        );
        assert_eq!(
            pairs(&config.values(&["held", "budget"], &excludes).unwrap()),
            [
                ("scale", json!(0.5), "budget"),
                ("detailBudget", json!([1, 1.4, 3]), "budget")
            ]
        );
        assert!(matches!(
            config.values(&["both"], &excludes),
            Err(Error::ExclusiveValues { profile, .. }) if profile == "both"
        ));
    }

    #[test]
    fn a_layer_replaces_a_built_in_profile_wholesale() {
        let config = config(r#"{ "profiles": { "gallery": { "detail": 2 } } }"#);

        assert_eq!(
            pairs(&config.values(&["gallery"], &none).unwrap()),
            [("detail", json!(2), "gallery")]
        );
        assert_eq!(
            config.profile("gallery").unwrap().0,
            &ProfileOrigin::File(PathBuf::from("/repo/.voxbenchconfig"))
        );
    }

    #[test]
    fn a_missing_base_and_a_cycle_are_refused() {
        let config = config(
            r#"{ "profiles": {
                "a": { "basedOn": ["missing"] },
                "b": { "basedOn": ["c"] },
                "c": { "basedOn": ["b"] }
            } }"#,
        );

        assert!(matches!(
            config.values(&["a"], &none),
            Err(Error::NoProfile { asked_by: Some(asked_by), .. }) if asked_by == "a"
        ));
        assert!(matches!(
            config.values(&["b"], &none),
            Err(Error::ProfileCycle { chain }) if chain == ["b", "c", "b"]
        ));
    }

    #[test]
    fn the_file_layer_holds_what_the_files_supply() {
        let config = config(
            r#"{
                "profiles": { "gallery": { "detail": 2 }, "mine": { "scale": 0.5 } },
                "stands": { "near": "1 2 3 0 10 1" }
            }"#,
        );

        let layer = config.file_layer().unwrap();

        assert_eq!(
            layer.profiles.keys().collect::<Vec<_>>(),
            ["gallery", "mine"]
        );
        assert_eq!(
            layer.stands.into_iter().collect::<Vec<_>>(),
            [("near".to_owned(), "1 2 3 0 10 1".to_owned())]
        );
        assert_eq!(config.stand("near"), Some("1 2 3 0 10 1"));
        assert_eq!(config.stand("high"), Some("1340 355 1310 0 30 1"));
        assert_eq!(BenchConfig::layered([]).file_layer(), None);
    }

    #[test]
    fn a_layer_reads_back_from_the_json_it_writes() {
        let config = config(
            r#"{
                "profiles": {
                    "mine": {
                        "description": "Mine",
                        "basedOn": ["gallery"],
                        "detailBudget": [1, 1.4, 3],
                        "pin": true
                    },
                    "bare": { "scale": 0.5 }
                },
                "stands": { "near": "1 2 3 0 10 1" }
            }"#,
        );

        let layer = config.file_layer().unwrap();
        let json = serde_json::to_vec_pretty(&layer).unwrap();

        assert_eq!(
            BenchLayerCodec.deserialize_prefs(&json, "").unwrap(),
            Some(layer)
        );
    }

    #[test]
    fn a_layer_with_an_unknown_key_is_refused() {
        let read = BenchLayerCodec.deserialize_prefs(br#"{ "stand": {} }"#, "");

        assert!(read.is_err());
    }
}
