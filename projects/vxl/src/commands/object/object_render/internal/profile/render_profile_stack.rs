use crate::{
    Error, Result,
    commands::{RenderProfile, RenderProfileSetters, ViewEntry},
};
use ty_preferences::{ProfileMerge, ProfileOrigin, ProfileSet};

/// Profiles stacked into one profile to apply whole. Views merge by name,
/// element by element, and each image and the rig merge as one element.
pub struct RenderProfileStack<'a> {
    profiles: &'a ProfileSet<RenderProfile>,

    merge: ProfileMerge<'a, RenderProfile>,

    profile: RenderProfile,
}

impl<'a> RenderProfileStack<'a> {
    /// An empty stack over `profiles`.
    pub(crate) fn new(profiles: &'a ProfileSet<RenderProfile>) -> Self {
        RenderProfileStack {
            profiles,
            merge: ProfileMerge::new(profiles),
            profile: RenderProfile::default(),
        }
    }

    /// Lands each profile of `names`, which `origin` lists, whole. A name
    /// listed twice errors, as does a built-in profile with a sky. A sky's
    /// paths land relative to the directory of the `.vxlconfig` holding its
    /// profile.
    pub(crate) fn land_profiles(&mut self, origin: &str, names: &[String]) -> Result<()> {
        for name in check_unique(origin, names)? {
            for (landed, member) in self.merge.land(origin, name, None)? {
                self.land_settings(&landed, member)?;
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

    /// The stacked profile, beside the profiles that set its images and pose.
    pub(crate) fn finish(self) -> Result<(RenderProfile, RenderProfileSetters)> {
        let mut setters = self.merge.finish()?;

        let images = (self.profile.images.keys())
            .map(|name| {
                let setter = setters
                    .remove(&image_setting(name))
                    .expect("a stacked image has the profile that set it");

                (name.clone(), setter)
            })
            .collect();

        let setters = RenderProfileSetters {
            images,
            pose: setters.remove("pose"),
        };

        Ok((self.profile, setters))
    }

    /// Lands the settings outside the views, images, and rig of the landed
    /// profile `name`.
    fn land_settings(&mut self, name: &str, member: &RenderProfile) -> Result<()> {
        let merge = &mut self.merge;
        let profile = &mut self.profile;

        merge.overlay(None, name, "to", &member.to, &mut profile.to);
        merge.overlay(None, name, "width", &member.width, &mut profile.width);
        merge.overlay(None, name, "height", &member.height, &mut profile.height);

        if let Some(sky) = &member.sky {
            let (origin, _) = (self.profiles)
                .get_with_origin("--profile", name)
                .expect("a landed profile is defined");

            let ProfileOrigin::File(config) = origin else {
                return Err(Error::usage(format!(
                    "the built-in profile `{name}` sets a sky, and a built-in has no \
                     directory for the sky's paths"
                )));
            };

            let directory = config.parent().expect("a `.vxlconfig` sits in a directory");

            if merge.claim(None, name, "sky") {
                profile.sky = Some(sky.clone().under(directory));
            }
        }

        merge.overlay(
            None,
            name,
            "reflections",
            &member.reflections,
            &mut profile.reflections,
        );

        merge.overlay(
            None,
            name,
            "occlusion",
            &member.occlusion,
            &mut profile.occlusion,
        );
        merge.overlay(
            None,
            name,
            "sceneScale",
            &member.scene_scale,
            &mut profile.scene_scale,
        );
        merge.overlay(None, name, "bloom", &member.bloom, &mut profile.bloom);
        merge.overlay(None, name, "pose", &member.pose, &mut profile.pose);

        Ok(())
    }

    /// Lands the views of the profile `name` and of its bases and `viewsFrom`
    /// imports.
    fn land_views(&mut self, origin: &str, name: &str) -> Result<()> {
        let part = Some("viewsFrom");

        for (name, profile) in self.merge.land(origin, name, part)? {
            for (view_name, entry) in &profile.views {
                let setting = |element| format!("view `{view_name}`'s {element}");

                if let Some(transform) = &entry.transform
                    && self.merge.claim(part, &name, setting("transform"))
                {
                    self.view(view_name).transform = Some(transform.clone());
                }

                if let Some(projection) = entry.projection
                    && self.merge.claim(part, &name, setting("projection"))
                {
                    self.view(view_name).projection = Some(projection);
                }

                if !entry.select.is_empty() && self.merge.claim(part, &name, setting("select")) {
                    self.view(view_name).select = entry.select.clone();
                }
            }
        }

        Ok(())
    }

    /// Lands the images of the profile `name` and of its bases and `imagesFrom`
    /// imports.
    fn land_images(&mut self, origin: &str, name: &str) -> Result<()> {
        let part = Some("imagesFrom");

        for (name, profile) in self.merge.land(origin, name, part)? {
            for (image_name, entry) in &profile.images {
                if self.merge.claim(part, &name, image_setting(image_name)) {
                    self.profile
                        .images
                        .insert(image_name.clone(), entry.clone());
                }
            }
        }

        Ok(())
    }

    /// Lands the rig of the profile `name` and of its bases and `lightsFrom`
    /// imports.
    fn land_lights(&mut self, origin: &str, name: &str) -> Result<()> {
        let part = Some("lightsFrom");

        for (name, profile) in self.merge.land(origin, name, part)? {
            (self.merge).overlay(
                part,
                &name,
                "lights",
                &profile.lights,
                &mut self.profile.lights,
            );
        }

        Ok(())
    }

    fn view(&mut self, name: &str) -> &mut ViewEntry {
        self.profile.views.entry(name.to_owned()).or_default()
    }
}

/// The setting the image `name` claims.
fn image_setting(name: &str) -> String {
    format!("image `{name}`")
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
        commands::{
            BloomEntry, ImageEntry, NonNegativeF64, OutputKind, PlayFps, PoseEntry,
            ProjectionEntry, ProjectionKind, RenderProfile, RenderProfileStack,
            built_in_render_profiles,
        },
        owned_names, profile_set_from_json,
    };
    use sky_json::{SkyEntry, SkyJsonBackground};
    use std::{collections::BTreeMap, num::NonZeroU32, path::PathBuf};
    use ty_preferences::ProfileSet;
    use voxsmith::operations::object::RenderReflections;

    /// The profiles `names` stacked whole.
    fn stack(profiles: &ProfileSet<RenderProfile>, names: &[&str]) -> Result<RenderProfile> {
        let mut stack = RenderProfileStack::new(profiles);
        stack.land_profiles("--profile", &owned_names(names))?;
        stack.finish().map(|(profile, _)| profile)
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
                    "views": { "plan": { "projection": { "kind": "orthographic" } } }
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
            Some(ProjectionEntry::defaults(ProjectionKind::Orthographic))
        );
        assert_eq!(stacked.lights.map(|lights| lights.len()), Some(1));
    }

    #[test]
    fn an_element_two_members_set_errors_naming_both() {
        let profiles = profile_set_from_json(&[
            (
                "a",
                r#"{ "views": { "hero": { "projection": { "kind": "perspective", "fov": 40 } } } }"#,
            ),
            (
                "b",
                r#"{ "views": { "hero": { "projection": { "kind": "orthographic" } } } }"#,
            ),
            ("wide", r#"{ "width": 1 }"#),
            ("wider", r#"{ "width": 2 }"#),
            (
                "pair",
                r#"{ "images": { "sides": { "kind": "sheet", "views": ["front", "top"] } } }"#,
            ),
            (
                "trio",
                r#"{ "images": { "sides": { "kind": "sheet", "views": ["front", "right", "top"] } } }"#,
            ),
        ]);

        let error = stack(&profiles, &["a", "b"]).unwrap_err().to_string();
        assert!(
            error.contains(
                "the profiles `a` and `b` both set view `hero`'s projection, and neither imports \
                 the other"
            ),
            "{error}"
        );

        let error = stack(&profiles, &["wide", "wider"])
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("`wide` and `wider` both set width"),
            "{error}"
        );

        let error = stack(&profiles, &["pair", "trio"]).unwrap_err().to_string();
        assert!(
            error.contains("`pair` and `trio` both set image `sides`, and neither imports"),
            "{error}"
        );
    }

    #[test]
    fn two_rigs_error_and_a_member_listed_twice_errors() {
        let profiles = ProfileSet::layered(built_in_render_profiles(), []);

        let error = stack(&profiles, &["studio", "flat"])
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("`studio` and `flat` both set lights"),
            "{error}"
        );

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
                "the profiles `studio` and `dark` both set lights, and neither imports the other"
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
        assert!(error.contains("`sunny` and `near` both set sky"), "{error}");

        let error = stack(&profiles, &["built-in"]).unwrap_err().to_string();
        assert!(
            error.contains("the built-in profile `built-in` sets a sky"),
            "{error}"
        );
    }

    #[test]
    fn views_from_imports_views_alone_and_the_importer_wins() {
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
                r#"{ "viewsFrom": ["base"], "views": { "hero": { "projection": { "kind": "perspective", "fov": 60 } } } }"#,
            ),
            (
                "clash",
                r#"{ "viewsFrom": ["base"], "views": { "hero": { "transform": { "kind": "orbit", "azimuth": 0, "elevation": 0 } } } }"#,
            ),
        ]);

        let stacked = stack(&profiles, &["wide-hero"]).unwrap();
        assert!(stacked.views["hero"].transform.is_some());
        assert!(stacked.views["hero"].projection.is_some());
        assert_eq!(stacked.width, None);
        assert_eq!(stacked.lights, None);

        let own = |name| (profiles.get("the test", name).unwrap().views["hero"].transform).clone();
        let stacked = stack(&profiles, &["base", "clash"]).unwrap();
        assert_eq!(stacked.views["hero"].transform, own("clash"));
        assert_ne!(own("clash"), own("base"));
    }

    #[test]
    fn an_importer_replaces_an_image_and_a_projection_whole() {
        let profiles = profile_set_from_json(&[
            (
                "base",
                r#"{
                    "views": { "plan": { "projection": { "kind": "orthographic", "scale": 2 } } },
                    "images": { "sides": { "kind": "sheet", "views": ["front", "top"], "borderWidth": 2 } }
                }"#,
            ),
            (
                "over",
                r#"{
                    "basedOn": ["base"],
                    "views": { "plan": { "projection": { "kind": "orthographic" } } },
                    "images": { "sides": { "kind": "sheet", "views": ["front"] } }
                }"#,
            ),
        ]);

        let stacked = stack(&profiles, &["over"]).unwrap();
        assert_eq!(
            stacked.views["plan"].projection,
            Some(ProjectionEntry::defaults(ProjectionKind::Orthographic))
        );
        assert!(
            matches!(
                &stacked.images["sides"],
                ImageEntry::Sheet { views, border_width: 8, .. } if views == &["front"]
            ),
            "{:?}",
            stacked.images["sides"]
        );
    }

    #[test]
    fn lights_from_imports_a_rig_the_importer_replaces() {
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
        assert!(
            error.contains("`studio` and `flat` both set lights"),
            "{error}"
        );

        let stacked = stack(&profiles, &["own-rig"]).unwrap();
        assert_eq!(stacked.lights.map(|lights| lights.len()), Some(1));
    }

    #[test]
    fn a_base_lands_whole_and_its_importer_wins_in_any_order() {
        let mut profiles = built_in_render_profiles();
        for (name, json) in [
            (
                "video",
                r#"{ "basedOn": ["glow", "turnaround", "studio"], "bloom": { "strength": 2 } }"#,
            ),
            ("lit-hero", r#"{ "basedOn": ["turnaround", "hero"] }"#),
        ] {
            profiles.insert(name.to_owned(), serde_json::from_str(json).unwrap());
        }
        let profiles = ProfileSet::layered(profiles, []);

        for names in [["glow", "video"], ["video", "glow"]] {
            let stacked = stack(&profiles, &names).unwrap();
            assert_eq!(
                stacked.bloom,
                Some(BloomEntry {
                    strength: NonNegativeF64(2.0),
                    ..BloomEntry::default()
                })
            );
            assert_eq!(stacked.views.len(), 5);
            assert_eq!(stacked.lights.map(|lights| lights.len()), Some(2));
        }

        // `turnaround` imports `hero`'s views and images, so the two bases
        // share them without an overlap.
        let stacked = stack(&profiles, &["lit-hero"]).unwrap();
        assert_eq!(stacked.views.len(), 5);
        assert_eq!(stacked.images.len(), 5);
    }

    #[test]
    fn an_importer_replaces_a_bloom_whole_and_two_blooms_side_by_side_error() {
        let profiles = profile_set_from_json(&[
            ("wide", r#"{ "bloom": { "radius": 0.1 } }"#),
            (
                "bright",
                r#"{ "basedOn": ["wide"], "bloom": { "strength": 2 } }"#,
            ),
            ("dim", r#"{ "bloom": { "strength": 0.5 } }"#),
        ]);

        // `bright` leaves out the radius, so its bloom takes the default one
        // over `wide`'s.
        let stacked = stack(&profiles, &["bright"]).unwrap();
        assert_eq!(
            stacked.bloom,
            Some(BloomEntry {
                strength: NonNegativeF64(2.0),
                ..BloomEntry::default()
            })
        );

        let error = stack(&profiles, &["wide", "dim"]).unwrap_err().to_string();
        assert!(
            error.contains(
                "the profiles `wide` and `dim` both set bloom, and neither imports the other"
            ),
            "{error}"
        );
    }

    #[test]
    fn the_output_and_the_pose_merge_whole_and_travel_with_based_on_alone() {
        let profiles = profile_set_from_json(&[
            (
                "strip",
                r#"{ "to": "png", "pose": { "kind": "filmstrip", "clip": "wave", "frames": 6 } }"#,
            ),
            (
                "video",
                r#"{ "basedOn": ["strip"], "to": "mp4", "pose": { "kind": "play", "clip": "wave", "fps": 30 } }"#,
            ),
            (
                "still",
                r#"{ "pose": { "kind": "still", "clip": "wave", "seconds": 1 } }"#,
            ),
            ("video-views", r#"{ "viewsFrom": ["video"] }"#),
        ]);

        for names in [["strip", "video"], ["video", "strip"]] {
            let stacked = stack(&profiles, &names).unwrap();
            assert_eq!(stacked.to, Some(NamedCliValue(OutputKind::Mp4)));
            assert_eq!(
                stacked.pose,
                Some(PoseEntry::Play {
                    clip: "wave".to_owned(),
                    fps: PlayFps(NonZeroU32::new(30).unwrap()),
                })
            );
        }

        let error = stack(&profiles, &["strip", "still"])
            .unwrap_err()
            .to_string();
        assert!(
            error.contains(
                "the profiles `strip` and `still` both set pose, and neither imports the other"
            ),
            "{error}"
        );

        let stacked = stack(&profiles, &["video-views"]).unwrap();
        assert_eq!((stacked.to, stacked.pose), (None, None));
    }

    #[test]
    fn the_reflections_merge_whole_and_travel_with_based_on_alone() {
        let profiles = profile_set_from_json(&[
            ("dull", r#"{ "reflections": "hemisphere" }"#),
            ("shiny", r#"{ "basedOn": ["dull"], "reflections": "sky" }"#),
            ("mirror", r#"{ "reflections": "sky" }"#),
            ("dull-views", r#"{ "viewsFrom": ["dull"] }"#),
        ]);
        let sky = Some(NamedCliValue(RenderReflections::Sky));

        for names in [["dull", "shiny"], ["shiny", "dull"]] {
            assert_eq!(stack(&profiles, &names).unwrap().reflections, sky);
        }

        let error = stack(&profiles, &["dull", "mirror"])
            .unwrap_err()
            .to_string();
        assert!(
            error.contains(
                "the profiles `dull` and `mirror` both set reflections, and neither imports \
                 the other"
            ),
            "{error}"
        );

        assert_eq!(stack(&profiles, &["dull-views"]).unwrap().reflections, None);
    }

    #[test]
    fn review_takes_glow_s_bloom_and_stacks_over_it() {
        let profiles = ProfileSet::layered(built_in_render_profiles(), []);
        let glow = stack(&profiles, &["glow"]).unwrap();

        for names in [["review", "glow"], ["glow", "review"]] {
            let review = stack(&profiles, &names).unwrap();
            assert_eq!(review.bloom, glow.bloom);
        }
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
        let (profile, _) = stack.finish().unwrap();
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
