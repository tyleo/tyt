use crate::{ImportWalk, Profile, ProfileError, ProfileSet};
use std::collections::{BTreeMap, BTreeSet};

/// One run's profiles merging into its settings. Of the profiles setting one
/// setting, the one importing the others wins.
pub struct ProfileMerge<'p, P> {
    profiles: &'p ProfileSet<P>,

    /// The profiles whose imports were found defined and free of cycles.
    checked: BTreeSet<String>,

    /// The profiles landed for each part.
    landed: BTreeMap<Option<String>, BTreeSet<String>>,

    /// Each claimed setting beside its claimants that no other claimant
    /// imports, in claim order.
    claims: BTreeMap<String, Vec<String>>,
}

impl<'p, P: Profile> ProfileMerge<'p, P> {
    /// A merge over `profiles` that has landed nothing.
    pub fn new(profiles: &'p ProfileSet<P>) -> Self {
        ProfileMerge {
            profiles,
            checked: BTreeSet::new(),
            landed: BTreeMap::new(),
            claims: BTreeMap::new(),
        }
    }

    /// Lands `part` of the profile `name` and returns the profiles newly landed
    /// for it, each after its imports. `None` stands for the settings only
    /// `basedOn` brings in. Errors on an undefined profile or a cycle through
    /// any mix of keys.
    pub fn land(
        &mut self,
        origin: &str,
        name: &str,
        part: Option<&str>,
    ) -> Result<Vec<(String, &'p P)>, ProfileError> {
        let every_edge = |profile: &'p P| {
            let mut edges = vec![("basedOn", profile.based_on())];
            edges.extend(profile.imports());
            edges
        };

        ImportWalk::new(self.profiles, &every_edge, &mut self.checked).visit(origin, name)?;

        let part_edges = |profile: &'p P| part_edges(profile, part);
        let landed = self.landed.entry(part.map(str::to_owned)).or_default();
        let mut walk = ImportWalk::new(self.profiles, &part_edges, landed);

        walk.visit(origin, name)?;

        Ok(walk.finish())
    }

    /// Records that the landed profile `name` sets `setting`, one of `part`'s
    /// settings, and returns whether `name`'s value stands over the earlier
    /// claimants'. It stands unless one of them imports `name`. A profile
    /// claims each setting once.
    pub fn claim(&mut self, part: Option<&str>, name: &str, setting: impl Into<String>) -> bool {
        let claimants = self.claims.entry(setting.into()).or_default();
        let imports =
            |importer: &str, imported: &str| imports(self.profiles, part, importer, imported);

        assert!(
            !claimants.iter().any(|claimant| claimant == name),
            "a landed profile claims each setting once"
        );

        if claimants.iter().any(|claimant| imports(claimant, name)) {
            return false;
        }

        claimants.retain(|claimant| !imports(name, claimant));
        claimants.push(name.to_owned());

        true
    }

    /// Claims `setting` for the landed profile `name` when `value` holds one,
    /// and copies it into `merged` when the claim stands.
    pub fn overlay<T: Clone>(
        &mut self,
        part: Option<&str>,
        name: &str,
        setting: &str,
        value: &Option<T>,
        merged: &mut Option<T>,
    ) {
        if let Some(value) = value
            && self.claim(part, name, setting)
        {
            *merged = Some(value.clone());
        }
    }

    /// Checks the claims, and returns each claimed setting beside the profile
    /// whose value stands. A setting that two claimants set errors when neither
    /// imports the other.
    pub fn finish(self) -> Result<BTreeMap<String, String>, ProfileError> {
        let mut setters = BTreeMap::new();

        for (setting, mut claimants) in self.claims {
            if let [first, second, ..] = claimants.as_slice() {
                return Err(ProfileError::Overlap {
                    setting,
                    names: [first.clone(), second.clone()],
                });
            }

            let setter = claimants.pop().expect("a claimed setting has a claimant");

            setters.insert(setting, setter);
        }

        Ok(setters)
    }
}

/// The import lists `part` follows in `profile`: its `basedOn` and the list
/// under the part's key.
fn part_edges<'p, P: Profile>(
    profile: &'p P,
    part: Option<&str>,
) -> Vec<(&'static str, &'p [String])> {
    let mut edges = vec![("basedOn", profile.based_on())];

    if let Some(part) = part {
        edges.push(
            profile
                .imports()
                .into_iter()
                .find(|(key, _)| *key == part)
                .unwrap_or_else(|| panic!("the profile takes the key `{part}`")),
        );
    }

    edges
}

/// Whether the profile `importer` reaches the profile `imported` through the
/// import lists `part` follows.
fn imports<P: Profile>(
    profiles: &ProfileSet<P>,
    part: Option<&str>,
    importer: &str,
    imported: &str,
) -> bool {
    let mut seen = BTreeSet::new();
    let mut pending = vec![importer];

    while let Some(name) = pending.pop() {
        let profile = profiles
            .get("a landed profile", name)
            .expect("a landed profile and its imports are defined");

        for (_, names) in part_edges(profile, part) {
            for name in names {
                if name == imported {
                    return true;
                }

                if seen.insert(name.as_str()) {
                    pending.push(name);
                }
            }
        }
    }

    false
}

#[cfg(test)]
mod tests {
    use crate::{
        Description, Profile, ProfileError, ProfileMerge, ProfileSet, profile_set_from_json,
    };
    use serde::Deserialize;
    use std::collections::BTreeMap;

    /// A profile holding a width outside every part, and views and lights
    /// that `viewsFrom` and `lightsFrom` bring in, keyed by name.
    #[derive(Debug, Default, Deserialize)]
    #[serde(default, deny_unknown_fields, rename_all = "camelCase")]
    struct TestProfile {
        based_on: Vec<String>,

        lights_from: Vec<String>,

        views_from: Vec<String>,

        width: Option<u32>,

        lights: BTreeMap<String, u32>,

        views: BTreeMap<String, u32>,
    }

    impl Profile for TestProfile {
        fn description(&self) -> Option<&Description> {
            None
        }

        fn based_on(&self) -> &[String] {
            &self.based_on
        }

        fn imports(&self) -> Vec<(&'static str, &[String])> {
            vec![
                ("lightsFrom", &self.lights_from),
                ("viewsFrom", &self.views_from),
            ]
        }
    }

    /// The settings a run merges.
    #[derive(Debug, Default, PartialEq)]
    struct Merged {
        width: Option<u32>,

        lights: BTreeMap<String, u32>,

        views: BTreeMap<String, u32>,
    }

    /// Merges `part` of the profile `name`, which `origin` asks for, into
    /// `merged`.
    fn land_part(
        merge: &mut ProfileMerge<'_, TestProfile>,
        merged: &mut Merged,
        origin: &str,
        name: &str,
        part: &str,
    ) -> Result<(), ProfileError> {
        for (landed, profile) in merge.land(origin, name, Some(part))? {
            let (settings, target) = match part {
                "lightsFrom" => (&profile.lights, &mut merged.lights),
                _ => (&profile.views, &mut merged.views),
            };

            for (key, value) in settings {
                if merge.claim(Some(part), &landed, format!("{part} `{key}`")) {
                    target.insert(key.clone(), *value);
                }
            }
        }

        Ok(())
    }

    /// What the profiles `names` merge into, each landed whole.
    fn merge(profiles: &ProfileSet<TestProfile>, names: &[&str]) -> Result<Merged, ProfileError> {
        let mut merge = ProfileMerge::new(profiles);
        let mut merged = Merged::default();

        for name in names {
            for (landed, profile) in merge.land("--profile", name, None)? {
                merge.overlay(None, &landed, "width", &profile.width, &mut merged.width);
            }

            land_part(&mut merge, &mut merged, "--profile", name, "lightsFrom")?;
            land_part(&mut merge, &mut merged, "--profile", name, "viewsFrom")?;
        }

        merge.finish()?;

        Ok(merged)
    }

    /// The settings `entries` holds, keyed by name.
    fn settings(entries: &[(&str, u32)]) -> BTreeMap<String, u32> {
        (entries.iter())
            .map(|(name, value)| ((*name).to_owned(), *value))
            .collect()
    }

    #[test]
    fn a_profile_takes_its_bases_settings_and_its_own_win() {
        let profiles = profile_set_from_json::<TestProfile>(&[
            ("root", r#"{ "width": 1, "views": { "a": 1, "b": 1 } }"#),
            ("base", r#"{ "basedOn": ["root"], "views": { "c": 2 } }"#),
            (
                "top",
                r#"{ "basedOn": ["base"], "width": 3, "views": { "b": 3 } }"#,
            ),
        ]);

        assert_eq!(
            merge(&profiles, &["top"]).unwrap(),
            Merged {
                width: Some(3),
                views: settings(&[("a", 1), ("b", 3), ("c", 2)]),
                ..Merged::default()
            }
        );
    }

    #[test]
    fn a_from_import_brings_its_part_with_its_bases_and_yields_to_the_importer() {
        let profiles = profile_set_from_json::<TestProfile>(&[
            ("root", r#"{ "width": 1, "views": { "a": 1, "b": 1 } }"#),
            ("base", r#"{ "basedOn": ["root"], "lights": { "key": 1 } }"#),
            (
                "top",
                r#"{ "viewsFrom": ["base"], "lightsFrom": ["base"], "views": { "a": 3 } }"#,
            ),
            ("over", r#"{ "basedOn": ["top"], "lights": { "key": 4 } }"#),
        ]);

        assert_eq!(
            merge(&profiles, &["over"]).unwrap(),
            Merged {
                width: None,
                lights: settings(&[("key", 4)]),
                views: settings(&[("a", 3), ("b", 1)]),
            }
        );
    }

    #[test]
    fn importing_decides_the_winner_whatever_the_landing_order() {
        let profiles = profile_set_from_json::<TestProfile>(&[
            ("glow", r#"{ "width": 1 }"#),
            ("video", r#"{ "basedOn": ["glow"], "width": 2 }"#),
        ]);

        assert_eq!(merge(&profiles, &["glow", "video"]).unwrap().width, Some(2));
        assert_eq!(merge(&profiles, &["video", "glow"]).unwrap().width, Some(2));
    }

    #[test]
    fn finish_gives_each_setting_the_profile_whose_value_stands() {
        let profiles = profile_set_from_json::<TestProfile>(&[
            ("root", r#"{ "width": 1, "views": { "a": 1, "b": 1 } }"#),
            ("top", r#"{ "basedOn": ["root"], "views": { "b": 2 } }"#),
        ]);
        let mut merge = ProfileMerge::new(&profiles);

        land_part(
            &mut merge,
            &mut Merged::default(),
            "--profile",
            "top",
            "viewsFrom",
        )
        .unwrap();

        let setters = merge.finish().unwrap();
        assert_eq!(setters["viewsFrom `a`"], "root");
        assert_eq!(setters["viewsFrom `b`"], "top");
    }

    #[test]
    fn profiles_side_by_side_error_on_a_shared_setting() {
        let profiles = profile_set_from_json::<TestProfile>(&[
            ("a", r#"{ "width": 1, "views": { "hero": 1 } }"#),
            ("b", r#"{ "width": 2, "views": { "hero": 2 } }"#),
            ("bases", r#"{ "basedOn": ["a", "b"] }"#),
            ("imports", r#"{ "viewsFrom": ["a", "b"] }"#),
            ("mixed", r#"{ "basedOn": ["a"], "viewsFrom": ["b"] }"#),
            (
                "settled",
                r#"{ "basedOn": ["a", "b"], "width": 3, "views": { "hero": 3 } }"#,
            ),
        ]);
        let error = |names: &[&str]| merge(&profiles, names).unwrap_err().to_string();

        for (names, setting) in [
            (&["a", "b"][..], "viewsFrom `hero`"),
            (&["bases"], "viewsFrom `hero`"),
            (&["imports"], "viewsFrom `hero`"),
            (&["mixed"], "viewsFrom `hero`"),
        ] {
            assert_eq!(
                error(names),
                format!(
                    "the profiles `a` and `b` both set {setting}, and neither imports the other"
                )
            );
        }

        assert!(error(&["b", "a"]).contains("`b` and `a` both set"));

        assert_eq!(
            merge(&profiles, &["settled"]).unwrap(),
            Merged {
                width: Some(3),
                views: settings(&[("hero", 3)]),
                ..Merged::default()
            }
        );
    }

    #[test]
    fn a_profile_many_paths_bring_lands_once() {
        let profiles = profile_set_from_json::<TestProfile>(&[
            ("root", "{}"),
            ("left", r#"{ "basedOn": ["root"] }"#),
            ("right", r#"{ "viewsFrom": ["root"] }"#),
            ("top", r#"{ "basedOn": ["left", "right"] }"#),
        ]);
        let mut merge = ProfileMerge::new(&profiles);
        let mut landed = |name, part| {
            (merge.land("--profile", name, part).unwrap().into_iter())
                .map(|(name, _)| name)
                .collect::<Vec<_>>()
        };

        assert_eq!(
            landed("top", Some("viewsFrom")),
            ["root", "left", "right", "top"]
        );
        assert!(landed("right", Some("viewsFrom")).is_empty());
        assert_eq!(landed("right", None), ["right"]);
    }

    #[test]
    fn a_cycle_through_any_mix_of_keys_errors() {
        let profiles = profile_set_from_json::<TestProfile>(&[
            ("a", r#"{ "basedOn": ["b"] }"#),
            ("b", r#"{ "viewsFrom": ["a"] }"#),
            ("lit", r#"{ "lightsFrom": ["seen"] }"#),
            ("seen", r#"{ "viewsFrom": ["lit"] }"#),
            ("lost", r#"{ "lightsFrom": ["nowhere"] }"#),
        ]);
        let error = |name| {
            ProfileMerge::new(&profiles)
                .land("--profile", name, None)
                .unwrap_err()
                .to_string()
        };

        assert_eq!(
            error("a"),
            "the profiles import each other in a cycle: `a`'s basedOn imports `b`, whose \
             viewsFrom imports `a`"
        );
        assert_eq!(
            error("lit"),
            "the profiles import each other in a cycle: `lit`'s lightsFrom imports `seen`, \
             whose viewsFrom imports `lit`"
        );

        let lost = error("lost");
        assert!(
            lost.contains("the profile `lost`'s lightsFrom asks for the profile `nowhere`"),
            "{lost}"
        );
    }
}
