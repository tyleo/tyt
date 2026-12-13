use crate::{Result, commands::SdfDocBuildProfile};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use ty_preferences::ProfileSet;

/// Lands the vars of the profile `name`, which `origin` asks for, into `vars`
/// after its `varsFrom` imports. A profile lands once however many imports
/// bring it, so a diamond import cannot undo an override.
pub fn land_profile_vars(
    profiles: &ProfileSet<SdfDocBuildProfile>,
    origin: &str,
    name: &str,
    vars: &mut BTreeMap<String, Value>,
) -> Result<()> {
    let order = profiles.import_order(
        origin,
        name,
        "varsFrom",
        |profile| &profile.vars_from,
        &mut BTreeSet::new(),
    )?;

    for (_, profile) in order {
        vars.extend(profile.vars.clone());
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::{
        Result,
        commands::{SdfDocBuildProfile, land_profile_vars},
        profile_set_from_json,
    };
    use serde_json::{Value, json};
    use std::collections::BTreeMap;
    use ty_preferences::ProfileSet;

    /// The vars the profile `name` lands.
    fn vars(
        profiles: &ProfileSet<SdfDocBuildProfile>,
        name: &str,
    ) -> Result<BTreeMap<String, Value>> {
        let mut vars = BTreeMap::new();
        land_profile_vars(profiles, "--profile", name, &mut vars)?;
        Ok(vars)
    }

    #[test]
    fn imports_land_in_order_ahead_of_the_profile_s_vars() {
        let profiles = profile_set_from_json(&[
            ("table", r#"{ "vars": { "legs": 4, "height": 0.75 } }"#),
            (
                "oak",
                r#"{ "runtime": "bun", "vars": { "wood": "oak", "legs": 3 } }"#,
            ),
            (
                "tall",
                r#"{ "varsFrom": ["table", "oak"], "vars": { "height": 1.1 } }"#,
            ),
        ]);

        assert_eq!(
            vars(&profiles, "tall").unwrap(),
            BTreeMap::from([
                ("height".to_owned(), json!(1.1)),
                ("legs".to_owned(), json!(3)),
                ("wood".to_owned(), json!("oak")),
            ])
        );
    }
}
