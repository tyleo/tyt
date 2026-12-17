use crate::{Result, commands::PaletteShowProfile};
use ty_preferences::{ProfileMerge, ProfileSet};
use voxsmith::operations::palette::PropertySelector;

/// Gathers the `palette show` selectors from the flags and the landed profiles
/// in arrival order.
pub struct PropertySelectorBuilder<'a> {
    merge: Option<ProfileMerge<'a, PaletteShowProfile>>,

    selectors: Vec<PropertySelector>,
}

impl<'a> PropertySelectorBuilder<'a> {
    /// A builder over `profiles`.
    pub(crate) fn new(profiles: Option<&'a ProfileSet<PaletteShowProfile>>) -> Self {
        PropertySelectorBuilder {
            merge: profiles.map(ProfileMerge::new),
            selectors: Vec::new(),
        }
    }

    /// Appends the `--property` selector.
    pub(crate) fn push_selector(&mut self, selector: PropertySelector) {
        self.selectors.push(selector);
    }

    /// Lands the profile `name`, which `origin` asks for, with its imports.
    pub(crate) fn land_profile(&mut self, origin: &str, name: &str) -> Result<()> {
        let order = (self.merge.as_mut())
            .expect("a profile flag loads the profiles")
            .land(origin, name, Some("propertiesFrom"))?;

        for (_, profile) in order {
            self.selectors
                .extend(profile.properties.iter().map(|entry| entry.0.clone()));
        }

        Ok(())
    }

    /// The gathered selectors, or the single default selecting every property
    /// of every palette when none arrived.
    pub(crate) fn finish(self) -> Vec<PropertySelector> {
        if self.selectors.is_empty() {
            vec![PropertySelector::default()]
        } else {
            self.selectors
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        commands::{PropertySelectorBuilder, parse_property_selector},
        profile_set_from_json,
    };
    use voxsmith::operations::palette::PropertySelector;

    /// The selector for `property` with the other fields defaulted.
    fn selector(property: &str) -> PropertySelector {
        parse_property_selector("*", property, "auto", "auto").unwrap()
    }

    #[test]
    fn imports_land_depth_first_and_each_profile_once() {
        let profiles = profile_set_from_json(&[
            ("base", r#"{ "properties": [{ "property": "baseColor" }] }"#),
            (
                "orm",
                r#"{ "propertiesFrom": ["base"], "properties": [{ "property": "metallic" }] }"#,
            ),
            (
                "pbr",
                r#"{ "propertiesFrom": ["base", "orm"], "properties": [{ "property": "emissiveColor" }] }"#,
            ),
        ]);
        let mut builder = PropertySelectorBuilder::new(Some(&profiles));

        builder.push_selector(selector("tint"));
        builder.land_profile("--profile", "pbr").unwrap();
        builder.land_profile("--properties-from", "orm").unwrap();

        assert_eq!(
            builder.finish(),
            [
                selector("tint"),
                selector("baseColor"),
                selector("metallic"),
                selector("emissiveColor"),
            ]
        );
    }

    #[test]
    fn no_selector_finishes_as_the_default() {
        let profiles = profile_set_from_json(&[("table", r#"{ "layout": "md-tables" }"#)]);
        let mut builder = PropertySelectorBuilder::new(Some(&profiles));

        builder.land_profile("--profile", "table").unwrap();

        assert_eq!(builder.finish(), [PropertySelector::default()]);
    }
}
