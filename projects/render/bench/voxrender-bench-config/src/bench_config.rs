use crate::{
    BenchLayer, BenchLayerCodec, BenchProfile, Error, ProfileValue, Result, overlay_value,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};
use ty_preferences::{
    DependenciesImpl, DeserializePrefs, ProfileOrigin, ProfileSet, load_application_prefs,
    read_section, resolve_prefs_paths,
};

const FILE_NAME: &str = ".voxbenchconfig";

/// The profiles and stands the bench apps' command lines take: the
/// built-ins under the `.voxbenchconfig` layers. Each name reads wholesale
/// from the last layer that holds it.
#[derive(Clone, Debug)]
pub struct BenchConfig {
    profiles: ProfileSet<BenchProfile>,

    stands: BTreeMap<String, (ProfileOrigin, String)>,

    /// Whether a `.voxbenchconfig` file is among the layers.
    files: bool,
}

impl BenchConfig {
    /// The built-ins under `layers`, each a `.voxbenchconfig`'s path with
    /// what it holds, in cascade order.
    pub fn layered(layers: impl IntoIterator<Item = (PathBuf, BenchLayer)>) -> Self {
        let built_in = (BenchLayerCodec
            .deserialize_prefs(include_bytes!("built_in_config.jsonc"), ""))
        .expect("the built-in config reads")
        .expect("the codec reads every file as a layer");

        let mut stands: BTreeMap<_, _> = (built_in.stands.into_iter())
            .map(|(name, text)| (name, (ProfileOrigin::BuiltIn, text)))
            .collect();

        let mut files = Vec::new();

        for (path, layer) in layers {
            let origin = ProfileOrigin::File(path.clone());

            stands.extend(
                (layer.stands.into_iter()).map(|(name, text)| (name, (origin.clone(), text))),
            );
            files.push((path, layer.profiles));
        }

        BenchConfig {
            files: !files.is_empty(),
            profiles: ProfileSet::layered(built_in.profiles, files),
            stands,
        }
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
        self.profiles.by_origin()
    }

    /// The stands in name order, each with its text and the layer that
    /// supplies it.
    pub fn stands(&self) -> impl Iterator<Item = (&str, &str, &ProfileOrigin)> {
        (self.stands.iter()).map(|(name, (origin, text))| (name.as_str(), text.as_str(), origin))
    }

    /// The text of the stand `name`.
    pub fn stand(&self, name: &str) -> Option<&str> {
        (self.stands.get(name)).map(|(_, text)| text.as_str())
    }

    /// The values the profiles `names` set, each over those before it, in
    /// the order the values were first set. A profile's values go over
    /// those of the profiles it builds on. A profile applies once, where the
    /// walk first reaches it. A value also goes over one whose key
    /// `excludes` says excludes its key. Errors if a profile or one it
    /// builds on is not defined, they build on each other in a cycle, or one
    /// sets two values that exclude each other.
    pub fn values(
        &self,
        names: &[&str],
        excludes: &dyn Fn(&str, &str) -> bool,
    ) -> Result<Vec<ProfileValue>> {
        let mut landed = BTreeSet::new();
        let mut values = Vec::new();

        for name in names {
            let order = (self.profiles)
                .import_order("--profile", name, "basedOn", based_on, &mut landed)
                .map_err(Error::Profile)?;

            for (name, profile) in order {
                let (origin, _) = (self.profiles)
                    .get_with_origin("--profile", &name)
                    .expect("the import order lists defined profiles");

                let keys: Vec<_> = profile.values.keys().collect();

                for (index, a) in keys.iter().enumerate() {
                    if let Some(b) = keys[index + 1..].iter().find(|b| excludes(a, b)) {
                        return Err(Error::ExclusiveValues {
                            profile: name,
                            keys: [(*a).clone(), (*b).clone()],
                        });
                    }
                }

                for (key, value) in &profile.values {
                    let set = ProfileValue {
                        key: key.clone(),
                        value: value.clone(),
                        profile: name.clone(),
                        origin: origin.clone(),
                    };

                    overlay_value(&mut values, set, excludes);
                }
            }
        }

        Ok(values)
    }

    /// The profiles and stands that the `.voxbenchconfig` files supply, as
    /// one layer. Returns `None` for no file.
    pub fn file_layer(&self) -> Option<BenchLayer> {
        let files = |origin: &ProfileOrigin| *origin != ProfileOrigin::BuiltIn;

        self.files.then(|| BenchLayer {
            profiles: (self.profiles.by_origin().into_iter())
                .filter(|(origin, _)| files(origin))
                .flat_map(|(_, profiles)| profiles)
                .map(|(name, profile)| (name.to_owned(), profile.clone()))
                .collect(),

            stands: (self.stands.iter())
                .filter(|(_, (origin, _))| files(origin))
                .map(|(name, (_, text))| (name.clone(), text.clone()))
                .collect(),
        })
    }
}

fn based_on(profile: &BenchProfile) -> &[String] {
    &profile.based_on
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use ty_preferences::ProfileError;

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
    fn a_profile_reached_twice_applies_once() {
        let config = config(
            r#"{ "profiles": {
                "base": { "detail": 1, "scale": 0.5 },
                "a": { "basedOn": ["base"], "detail": 2 },
                "b": { "basedOn": ["base"], "insets": true }
            } }"#,
        );

        let values = [
            ("detail", json!(2), "a"),
            ("scale", json!(0.5), "base"),
            ("insets", json!(true), "b"),
        ];

        assert_eq!(pairs(&config.values(&["a", "b"], &none).unwrap()), values);
        assert_eq!(
            pairs(&config.values(&["a", "b", "base"], &none).unwrap()),
            values
        );
    }

    #[test]
    fn a_value_goes_over_one_whose_option_it_excludes() {
        let config = config(
            r#"{ "profiles": {
                "budget": { "detailBudget": [1, 1.4, 3], "scale": 0.5 },
                "held": { "basedOn": ["budget"], "detail": 2 },
                "moving": { "detailBudget": [1, 2, 3] },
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
            pairs(&config.values(&["held", "moving"], &excludes).unwrap()),
            [
                ("scale", json!(0.5), "budget"),
                ("detailBudget", json!([1, 2, 3]), "moving")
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
        assert!(config.profiles().iter().any(|(origin, profiles)| {
            **origin == ProfileOrigin::File(PathBuf::from("/repo/.voxbenchconfig"))
                && profiles.iter().any(|(name, _)| *name == "gallery")
        }));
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
            Err(Error::Profile(ProfileError::Undefined { asked_by, .. }))
                if asked_by == "the profile `a`'s basedOn"
        ));
        assert!(matches!(
            config.values(&["b"], &none),
            Err(Error::Profile(ProfileError::Cycle { chain, .. })) if chain == ["b", "c", "b"]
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
