use crate::commands::MeshProfile;
use jsonc_parser::{ParseOptions, parse_to_serde_value};
use std::collections::BTreeMap;

/// The built-in profiles, parsed from the jsonc map the binary embeds.
pub fn built_in_profiles() -> BTreeMap<String, MeshProfile> {
    let options = ParseOptions {
        allow_comments: true,
        allow_loose_object_property_names: false,
        allow_trailing_commas: true,
        allow_missing_commas: false,
        allow_single_quoted_strings: false,
        allow_hexadecimal_numbers: false,
        allow_unary_plus_numbers: false,
    };

    parse_to_serde_value(include_str!("built_in_profiles.jsonc"), &options)
        .expect("the embedded profiles are well-formed jsonc following the schema")
}

#[cfg(test)]
mod tests {
    use crate::commands::built_in_profiles;
    use ty_preferences::Profile;

    #[test]
    fn the_six_built_ins_load() {
        assert_eq!(
            built_in_profiles().keys().collect::<Vec<_>>(),
            ["albedo", "defaults", "emissive", "glass", "orm", "pbr"]
        );
    }

    #[test]
    fn every_built_in_carries_a_description() {
        for (name, profile) in built_in_profiles() {
            assert!(profile.description().is_some(), "{name}");
        }
    }
}
