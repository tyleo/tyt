use crate::{BenchLayer, BenchLayerCodec, BenchProfile, BenchStand, Error, Result};
use std::{
    collections::BTreeMap,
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

    stands: BTreeMap<String, (ProfileOrigin, BenchStand)>,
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
            .map(|(name, stand)| (name, (ProfileOrigin::BuiltIn, stand)))
            .collect();

        let mut files = Vec::new();

        for (path, layer) in layers {
            let origin = ProfileOrigin::File(path.clone());

            stands.extend(
                (layer.stands.into_iter()).map(|(name, stand)| (name, (origin.clone(), stand))),
            );
            files.push((path, layer.profiles));
        }

        BenchConfig {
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
                    error: error.to_string(),
                }
            })?;

        Ok(Self::layered(layer.map(|layer| (path, layer))))
    }

    /// The profiles, merged from the layers into one set of names.
    pub fn profile_set(&self) -> &ProfileSet<BenchProfile> {
        &self.profiles
    }

    /// The stands in name order, each with the layer that supplies it.
    pub fn stands(&self) -> impl Iterator<Item = (&str, &BenchStand, &ProfileOrigin)> {
        (self.stands.iter()).map(|(name, (origin, stand))| (name.as_str(), stand, origin))
    }

    /// The stand `name`.
    pub fn stand(&self, name: &str) -> Option<BenchStand> {
        (self.stands.get(name)).map(|(_, stand)| *stand)
    }

    /// The profiles and stands that the `.voxbenchconfig` files supply, as
    /// one layer. The layer is empty with no file.
    pub fn file_layer(&self) -> BenchLayer {
        let files = |origin: &ProfileOrigin| *origin != ProfileOrigin::BuiltIn;

        BenchLayer {
            profiles: (self.profiles.by_origin().into_iter())
                .filter(|(origin, _)| files(origin))
                .flat_map(|(_, profiles)| profiles)
                .map(|(name, profile)| (name.to_owned(), profile.clone()))
                .collect(),

            stands: (self.stands.iter())
                .filter(|(_, (origin, _))| files(origin))
                .map(|(name, (_, stand))| (name.clone(), *stand))
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{BenchConfig, BenchLayer, BenchLayerCodec, PositiveF64};
    use std::path::PathBuf;
    use ty_preferences::{DeserializePrefs, ProfileOrigin};

    /// The built-ins under one layer of `json`.
    fn config(json: &str) -> BenchConfig {
        let layer = BenchLayerCodec
            .deserialize_prefs(json.as_bytes(), "")
            .unwrap()
            .unwrap();

        BenchConfig::layered([(PathBuf::from("/repo/.voxbenchconfig"), layer)])
    }

    #[test]
    fn a_layer_replaces_a_built_in_profile_wholesale() {
        let config = config(r#"{ "profiles": { "gallery": { "tour": 2 } } }"#);
        let gallery = config.profile_set().get("the test", "gallery").unwrap();

        assert_eq!(gallery.tour, Some(PositiveF64::try_from(2.0).unwrap()));
        assert_eq!(gallery.detail, None);
        assert!(
            config
                .profile_set()
                .by_origin()
                .iter()
                .any(|(origin, profiles)| {
                    **origin == ProfileOrigin::File(PathBuf::from("/repo/.voxbenchconfig"))
                        && profiles.iter().any(|(name, _)| *name == "gallery")
                })
        );
    }

    #[test]
    fn the_file_layer_holds_what_the_files_supply() {
        let config = config(
            r#"{
                "profiles": { "gallery": { "tour": 2 }, "mine": { "insets": false } },
                "stands": { "near": "1 2 3 0 10 1" }
            }"#,
        );

        let layer = config.file_layer();
        let near = "1 2 3 0 10 1".parse().unwrap();

        assert_eq!(
            layer.profiles.keys().collect::<Vec<_>>(),
            ["gallery", "mine"]
        );
        assert_eq!(
            layer.stands.into_iter().collect::<Vec<_>>(),
            [("near".to_owned(), near)]
        );
        assert_eq!(config.stand("near"), Some(near));
        assert_eq!(BenchConfig::layered([]).file_layer(), BenchLayer::default());
    }

    #[test]
    fn a_layer_reads_back_from_the_json_it_writes() {
        let config = config(
            r#"{
                "profiles": {
                    "mine": {
                        "description": "Mine",
                        "basedOn": ["gallery"],
                        "detail": { "kind": "budget", "rungs": [1, 1.4, 3] },
                        "pin": true
                    },
                    "bare": { "scale": 0.5 }
                },
                "stands": { "near": "1 2 3 0 10 1" }
            }"#,
        );

        let layer = config.file_layer();
        let json = serde_json::to_vec_pretty(&layer).unwrap();

        assert_eq!(
            BenchLayerCodec.deserialize_prefs(&json, "").unwrap(),
            Some(layer)
        );
    }

    #[test]
    fn a_layer_with_an_unknown_key_or_a_bad_value_errors_at_its_path() {
        let error = |json: &str| {
            (BenchLayerCodec.deserialize_prefs(json.as_bytes(), ""))
                .unwrap_err()
                .to_string()
        };

        assert!(error(r#"{ "stand": {} }"#).contains("unknown field `stand`"));
        assert_eq!(
            error(r#"{ "profiles": { "mine": { "detail": { "kind": "held", "pixels": -1 } } } }"#),
            "profiles.mine.detail: `-1` must be 0 or more"
        );
        assert!(
            error(r#"{ "profiles": { "mine": { "historyBudget": [1, 0.7, 0.5] } } }"#)
                .starts_with("profiles.mine.historyBudget: unknown field `historyBudget`")
        );
        assert!(
            error(r#"{ "profiles": { "mine": { "sky": { "kind": "file", "path": "a" } } } }"#)
                .starts_with("profiles.mine.sky: missing field `key`")
        );
    }
}
