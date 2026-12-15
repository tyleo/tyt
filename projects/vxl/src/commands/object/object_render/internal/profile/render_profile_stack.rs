use crate::{
    Error, Result,
    commands::{ImageEntry, RenderProfile, ViewEntry},
};
use std::collections::{BTreeMap, BTreeSet};
use ty_preferences::{ProfileOrigin, ProfileSet};

/// Profiles stacked into one profile to apply whole. Views and images merge
/// by name, element by element. The lights merge as one element, the rig. A
/// profile's `viewsFrom`, `imagesFrom`, and `lightsFrom` imports land
/// depth-first ahead of its views, images, and rig. Each profile's views,
/// images, and rig land once, however many members and imports bring them. An
/// element two profiles set errors. A sky's paths land relative to the
/// directory of the `.vxlconfig` holding its profile.
pub struct RenderProfileStack<'a> {
    profiles: &'a ProfileSet<RenderProfile>,

    profile: RenderProfile,

    // Each set element and the profile that set it.
    claims: BTreeMap<String, String>,

    landed_views: BTreeSet<String>,

    landed_images: BTreeSet<String>,

    landed_lights: BTreeSet<String>,
}

impl<'a> RenderProfileStack<'a> {
    /// An empty stack over `profiles`.
    pub(crate) fn new(profiles: &'a ProfileSet<RenderProfile>) -> Self {
        RenderProfileStack {
            profiles,
            profile: RenderProfile::default(),
            claims: BTreeMap::new(),
            landed_views: BTreeSet::new(),
            landed_images: BTreeSet::new(),
            landed_lights: BTreeSet::new(),
        }
    }

    /// Lands each profile of `names`, which `origin` lists, whole. A name
    /// listed twice errors, as does a built-in profile with a sky.
    pub(crate) fn land_profiles(&mut self, origin: &str, names: &[String]) -> Result<()> {
        for name in check_unique(origin, names)? {
            let (member_origin, member) = self.profiles.get_with_origin(origin, name)?;

            if let Some(width) = member.width {
                self.claim(name, "width".to_owned())?;
                self.profile.width = Some(width);
            }

            if let Some(height) = member.height {
                self.claim(name, "height".to_owned())?;
                self.profile.height = Some(height);
            }

            if let Some(sky) = &member.sky {
                let ProfileOrigin::File(config) = member_origin else {
                    return Err(Error::usage(format!(
                        "the built-in profile `{name}` sets a sky, and a built-in has no \
                         directory for the sky's paths"
                    )));
                };

                let directory = config.parent().expect("a `.vxlconfig` sits in a directory");

                self.claim(name, "sky".to_owned())?;
                self.profile.sky = Some(sky.clone().under(directory));
            }

            if let Some(occlusion) = member.occlusion {
                self.claim(name, "occlusion".to_owned())?;
                self.profile.occlusion = Some(occlusion);
            }

            if let Some(scene_scale) = member.scene_scale {
                self.claim(name, "sceneScale".to_owned())?;
                self.profile.scene_scale = Some(scene_scale);
            }

            if let Some(strength) = member.bloom_strength {
                self.claim(name, "bloomStrength".to_owned())?;
                self.profile.bloom_strength = Some(strength);
            }

            if let Some(radius) = member.bloom_radius {
                self.claim(name, "bloomRadius".to_owned())?;
                self.profile.bloom_radius = Some(radius);
            }

            if let Some(threshold) = member.bloom_threshold {
                self.claim(name, "bloomThreshold".to_owned())?;
                self.profile.bloom_threshold = Some(threshold);
            }

            self.land_views(origin, name)?;
            self.land_images(origin, name)?;
            self.land_lights(origin, name)?;
        }

        Ok(())
    }

    /// Lands the views alone of each profile of `names`, which `origin`
    /// lists. A name listed twice errors.
    pub(crate) fn land_view_sets(&mut self, origin: &str, names: &[String]) -> Result<()> {
        for name in check_unique(origin, names)? {
            self.land_views(origin, name)?;
        }

        Ok(())
    }

    /// Lands the images alone of each profile of `names`, which `origin`
    /// lists. A name listed twice errors.
    pub(crate) fn land_image_sets(&mut self, origin: &str, names: &[String]) -> Result<()> {
        for name in check_unique(origin, names)? {
            self.land_images(origin, name)?;
        }

        Ok(())
    }

    /// Lands the rig alone of each profile of `names`, which `origin` lists.
    /// A name listed twice errors.
    pub(crate) fn land_rigs(&mut self, origin: &str, names: &[String]) -> Result<()> {
        for name in check_unique(origin, names)? {
            self.land_lights(origin, name)?;
        }

        Ok(())
    }

    /// Whether any landed profile set a view.
    pub(crate) fn has_views(&self) -> bool {
        !self.profile.views.is_empty()
    }

    /// Whether any landed profile set an image.
    pub(crate) fn has_images(&self) -> bool {
        !self.profile.images.is_empty()
    }

    /// Whether any landed profile set the rig, an empty one included.
    pub(crate) fn has_rig(&self) -> bool {
        self.profile.lights.is_some()
    }

    /// The stacked profile.
    pub(crate) fn finish(self) -> RenderProfile {
        self.profile
    }

    /// Lands the views of the profile `name`, which `origin` asks for, after
    /// its `viewsFrom` imports.
    fn land_views(&mut self, origin: &str, name: &str) -> Result<()> {
        let order = self.profiles.import_order(
            origin,
            name,
            "viewsFrom",
            |profile| &profile.views_from,
            &mut self.landed_views,
        )?;

        for (name, profile) in order {
            for (view_name, entry) in &profile.views {
                let entry_origin = format!("view `{view_name}`");

                if let Some(transform) = &entry.transform {
                    self.claim(&name, format!("{entry_origin}'s transform"))?;
                    self.view(view_name).transform = Some(transform.clone());
                }

                if let Some(projection) = entry.projection {
                    self.claim(&name, format!("{entry_origin}'s projection"))?;
                    self.view(view_name).projection = Some(projection);
                }

                if let Some(fov) = entry.fov {
                    self.claim(&name, format!("{entry_origin}'s fov"))?;
                    self.view(view_name).fov = Some(fov);
                }

                if let Some(scale) = entry.scale {
                    self.claim(&name, format!("{entry_origin}'s scale"))?;
                    self.view(view_name).scale = Some(scale);
                }

                if !entry.select.is_empty() {
                    self.claim(&name, format!("{entry_origin}'s select"))?;
                    self.view(view_name).select = entry.select.clone();
                }
            }
        }

        Ok(())
    }

    /// Lands the images of the profile `name`, which `origin` asks for, after
    /// its `imagesFrom` imports.
    fn land_images(&mut self, origin: &str, name: &str) -> Result<()> {
        let order = self.profiles.import_order(
            origin,
            name,
            "imagesFrom",
            |profile| &profile.images_from,
            &mut self.landed_images,
        )?;

        for (name, profile) in order {
            for (image_name, entry) in &profile.images {
                let entry_origin = format!("image `{image_name}`");

                // An empty entry still declares the image.
                self.image(image_name);

                if let Some(kind) = entry.kind {
                    self.claim(&name, format!("{entry_origin}'s kind"))?;
                    self.image(image_name).kind = Some(kind);
                }

                if let Some(view) = &entry.view {
                    self.claim(&name, format!("{entry_origin}'s view"))?;
                    self.image(image_name).view = Some(view.clone());
                }

                if !entry.views.is_empty() {
                    self.claim(&name, format!("{entry_origin}'s views"))?;
                    self.image(image_name).views = entry.views.clone();
                }

                if let Some(width) = entry.border_width {
                    self.claim(&name, format!("{entry_origin}'s border width"))?;
                    self.image(image_name).border_width = Some(width);
                }

                if let Some(color) = entry.border_color {
                    self.claim(&name, format!("{entry_origin}'s border color"))?;
                    self.image(image_name).border_color = Some(color);
                }
            }
        }

        Ok(())
    }

    /// Lands the rig of the profile `name`, which `origin` asks for, after its
    /// `lightsFrom` imports.
    fn land_lights(&mut self, origin: &str, name: &str) -> Result<()> {
        let order = self.profiles.import_order(
            origin,
            name,
            "lightsFrom",
            |profile| &profile.lights_from,
            &mut self.landed_lights,
        )?;

        for (name, profile) in order {
            if let Some(lights) = &profile.lights {
                self.claim(&name, "lights".to_owned())?;
                self.profile.lights = Some(lights.clone());
            }
        }

        Ok(())
    }

    fn view(&mut self, name: &str) -> &mut ViewEntry {
        self.profile.views.entry(name.to_owned()).or_default()
    }

    fn image(&mut self, name: &str) -> &mut ImageEntry {
        self.profile.images.entry(name.to_owned()).or_default()
    }

    fn claim(&mut self, name: &str, element: String) -> Result<()> {
        if let Some(earlier) = self.claims.get(&element) {
            return Err(Error::usage(format!(
                "the profile `{name}` sets {element}, which the profile `{earlier}` sets already"
            )));
        }

        self.claims.insert(element, name.to_owned());

        Ok(())
    }
}

/// `names`, which `origin` lists, checked to list no name twice.
fn check_unique<'n>(origin: &str, names: &'n [String]) -> Result<&'n [String]> {
    for (position, name) in (0..).zip(names) {
        if names[..position].contains(name) {
            return Err(Error::usage(format!("{origin} lists `{name}` twice")));
        }
    }

    Ok(names)
}

#[cfg(test)]
mod tests {
    use crate::{
        NamedCliValue, Result,
        commands::{ProjectionKind, RenderProfile, RenderProfileStack, built_in_render_profiles},
        owned_names, profile_set_from_json,
    };
    use sky_json::{SkyEntry, SkyJsonBackground};
    use std::{collections::BTreeMap, path::PathBuf};
    use ty_preferences::ProfileSet;

    /// The profiles `names` stacked whole.
    fn stack(profiles: &ProfileSet<RenderProfile>, names: &[&str]) -> Result<RenderProfile> {
        let mut stack = RenderProfileStack::new(profiles);
        stack.land_profiles("--profile", &owned_names(names))?;
        Ok(stack.finish())
    }

    /// The profiles `entries` defines as json, in a `.vxlconfig` at `path`.
    fn layer(path: &str, entries: &[(&str, &str)]) -> (PathBuf, BTreeMap<String, RenderProfile>) {
        let profiles = entries
            .iter()
            .map(|(name, json)| ((*name).to_owned(), serde_json::from_str(json).unwrap()))
            .collect();

        (PathBuf::from(path), profiles)
    }

    #[test]
    fn views_merge_by_name_and_a_rig_joins_a_view_set() {
        let profiles = profile_set_from_json(&[
            (
                "views",
                r#"{
                    "width": 256,
                    "views": {
                        "hero": { "transform": { "kind": "orbit", "azimuth": 45, "elevation": 30 } },
                        "plan": { "transform": { "kind": "orbit", "azimuth": 0, "elevation": 90 } }
                    }
                }"#,
            ),
            (
                "flat-plan",
                r#"{
                    "height": 128,
                    "views": { "plan": { "projection": "orthographic" } }
                }"#,
            ),
            (
                "rig",
                r#"{ "lights": [{ "kind": "hemisphere", "strength": 1 }] }"#,
            ),
        ]);

        let stacked = stack(&profiles, &["views", "flat-plan", "rig"]).unwrap();

        assert_eq!(stacked.width.map(u32::from), Some(256));
        assert_eq!(stacked.height.map(u32::from), Some(128));
        assert_eq!(stacked.views.keys().collect::<Vec<_>>(), ["hero", "plan"]);
        assert!(stacked.views["plan"].transform.is_some());
        assert_eq!(
            stacked.views["plan"].projection,
            Some(NamedCliValue(ProjectionKind::Orthographic))
        );
        assert_eq!(stacked.lights.map(|lights| lights.len()), Some(1));
    }

    #[test]
    fn an_element_two_members_set_errors_naming_both() {
        let profiles = profile_set_from_json(&[
            ("a", r#"{ "views": { "hero": { "fov": 40 } } }"#),
            ("b", r#"{ "views": { "hero": { "fov": 50 } } }"#),
            ("wide", r#"{ "width": 1 }"#),
            ("wider", r#"{ "width": 2 }"#),
            (
                "pair",
                r#"{ "images": { "sides": { "kind": "sheet", "views": ["front", "top"] } } }"#,
            ),
            (
                "trio",
                r#"{ "images": { "sides": { "views": ["front", "right", "top"] } } }"#,
            ),
        ]);

        let error = stack(&profiles, &["a", "b"]).unwrap_err().to_string();
        assert!(
            error.contains(
                "the profile `b` sets view `hero`'s fov, which the profile `a` sets already"
            ),
            "{error}"
        );

        let error = stack(&profiles, &["wide", "wider"])
            .unwrap_err()
            .to_string();
        assert!(error.contains("`wider` sets width"), "{error}");

        let error = stack(&profiles, &["pair", "trio"]).unwrap_err().to_string();
        assert!(
            error.contains("`trio` sets image `sides`'s views"),
            "{error}"
        );
    }

    #[test]
    fn two_rigs_error_and_a_member_listed_twice_errors() {
        let profiles = ProfileSet::layered(built_in_render_profiles(), []);

        let error = stack(&profiles, &["studio", "flat"])
            .unwrap_err()
            .to_string();
        assert!(error.contains("`flat` sets lights"), "{error}");

        let error = stack(&profiles, &["hero", "hero"]).unwrap_err().to_string();
        assert!(error.contains("--profile lists `hero` twice"), "{error}");

        let stacked = stack(&profiles, &["turnaround", "studio"]).unwrap();
        assert_eq!(
            stacked.views.keys().collect::<Vec<_>>(),
            ["back", "front", "hero", "left", "right"]
        );
        assert_eq!(stacked.lights.map(|lights| lights.len()), Some(2));
    }

    #[test]
    fn an_empty_rig_claims_the_rig() {
        let profiles = ProfileSet::layered(built_in_render_profiles(), []);

        let stacked = stack(&profiles, &["turnaround", "dark"]).unwrap();
        assert_eq!(stacked.lights, Some(Vec::new()));

        let error = stack(&profiles, &["studio", "dark"])
            .unwrap_err()
            .to_string();
        assert!(
            error.contains(
                "the profile `dark` sets lights, which the profile `studio` sets already"
            ),
            "{error}"
        );

        let mut stack = RenderProfileStack::new(&profiles);
        stack
            .land_rigs("--lights-from", &owned_names(&["dark"]))
            .unwrap();
        assert!(stack.has_rig());
    }

    #[test]
    fn a_sky_s_paths_land_beside_the_vxlconfig_holding_its_profile() {
        let sky = |path: &str| {
            format!(r#"{{ "sky": {{ "kind": "file", "path": "{path}", "key": "noon" }} }}"#)
        };
        let mut built_ins = built_in_render_profiles();
        built_ins.insert(
            "built-in".to_owned(),
            serde_json::from_str(&sky("a.sky.json")).unwrap(),
        );
        let profiles = ProfileSet::layered(
            built_ins,
            [
                layer(
                    "/repo/.vxlconfig",
                    &[
                        ("valley", &sky("sky/valley.sky.json")),
                        ("pinned", &sky("/skies/dusk.sky.json")),
                        (
                            "sunny",
                            r##"{ "sky": { "kind": "embedded", "value": { "background": { "kind": "equirect", "image": "sky/wide.png" }, "sprites": [{ "image": "sun.png", "width": 8, "rotation": [0, 0, 0, 1] }] } } }"##,
                        ),
                    ],
                ),
                layer("/repo/sub/.vxlconfig", &[("near", &sky("near.sky.json"))]),
            ],
        );
        let sky_of = |name| stack(&profiles, &[name]).unwrap().sky.unwrap();
        let path = |name| match sky_of(name) {
            SkyEntry::File { path, .. } => path,
            other => panic!("{other:?}"),
        };

        assert_eq!(path("valley"), PathBuf::from("/repo/sky/valley.sky.json"));
        assert_eq!(path("near"), PathBuf::from("/repo/sub/near.sky.json"));
        assert_eq!(path("pinned"), PathBuf::from("/skies/dusk.sky.json"));

        let SkyEntry::Embedded { value } = sky_of("sunny") else {
            panic!("`sunny` is written in place");
        };
        assert_eq!(
            value.background,
            SkyJsonBackground::Equirect {
                image: PathBuf::from("/repo/sky/wide.png")
            }
        );
        assert_eq!(value.sprites[0].image, PathBuf::from("/repo/sun.png"));

        let error = stack(&profiles, &["sunny", "near"])
            .unwrap_err()
            .to_string();
        assert!(error.contains("`near` sets sky"), "{error}");

        let error = stack(&profiles, &["built-in"]).unwrap_err().to_string();
        assert!(
            error.contains("the built-in profile `built-in` sets a sky"),
            "{error}"
        );
    }

    #[test]
    fn views_from_imports_views_alone_ahead_of_the_profile_s_own() {
        let profiles = profile_set_from_json(&[
            (
                "base",
                r#"{
                    "width": 256,
                    "views": { "hero": { "transform": { "kind": "orbit", "azimuth": 45, "elevation": 30 } } },
                    "lights": [{ "kind": "hemisphere", "strength": 1 }]
                }"#,
            ),
            (
                "wide-hero",
                r#"{ "viewsFrom": ["base"], "views": { "hero": { "fov": 60 } } }"#,
            ),
            (
                "clash",
                r#"{ "viewsFrom": ["base"], "views": { "hero": { "transform": { "kind": "orbit", "azimuth": 0, "elevation": 0 } } } }"#,
            ),
        ]);

        let stacked = stack(&profiles, &["wide-hero"]).unwrap();
        assert!(stacked.views["hero"].transform.is_some());
        assert!(stacked.views["hero"].fov.is_some());
        assert_eq!(stacked.width, None);
        assert_eq!(stacked.lights, None);

        let error = stack(&profiles, &["clash"]).unwrap_err().to_string();
        assert!(
            error.contains(
                "the profile `clash` sets view `hero`'s transform, which the profile `base` sets already"
            ),
            "{error}"
        );
    }

    #[test]
    fn lights_from_imports_one_rig() {
        let mut profiles = built_in_render_profiles();
        for (name, json) in [
            (
                "lit",
                r#"{ "viewsFrom": ["top"], "lightsFrom": ["studio"] }"#,
            ),
            ("two-rigs", r#"{ "lightsFrom": ["studio", "flat"] }"#),
            (
                "own-rig",
                r#"{ "lightsFrom": ["studio"], "lights": [{ "kind": "hemisphere" }] }"#,
            ),
        ] {
            profiles.insert(name.to_owned(), serde_json::from_str(json).unwrap());
        }
        let profiles = ProfileSet::layered(profiles, []);

        let stacked = stack(&profiles, &["lit"]).unwrap();
        assert_eq!(stacked.views.keys().collect::<Vec<_>>(), ["top"]);
        assert_eq!(stacked.lights.map(|lights| lights.len()), Some(2));

        let error = stack(&profiles, &["two-rigs"]).unwrap_err().to_string();
        assert!(error.contains("`flat` sets lights"), "{error}");

        let error = stack(&profiles, &["own-rig"]).unwrap_err().to_string();
        assert!(error.contains("`own-rig` sets lights"), "{error}");
    }

    #[test]
    fn the_halves_land_alone_and_a_whole_profile_lands_its_half_once() {
        let profiles = ProfileSet::layered(built_in_render_profiles(), []);

        let mut stack = RenderProfileStack::new(&profiles);
        stack
            .land_view_sets("--views-from", &owned_names(&["turnaround"]))
            .unwrap();
        assert!(stack.has_views() && !stack.has_rig());

        stack
            .land_rigs("--lights-from", &owned_names(&["studio"]))
            .unwrap();
        assert!(stack.has_rig());

        // `hero` came in through `turnaround`, so the whole profile lands
        // nothing new.
        stack
            .land_profiles("--profile", &owned_names(&["hero"]))
            .unwrap();
        let profile = stack.finish();
        assert_eq!(profile.views.len(), 5);
        assert_eq!(profile.lights.map(|lights| lights.len()), Some(2));

        let mut stack = RenderProfileStack::new(&profiles);
        let error = stack
            .land_rigs("--lights-from", &owned_names(&["studio", "studio"]))
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("--lights-from lists `studio` twice"),
            "{error}"
        );
    }
}
