use crate::BenchLayer;
use jsonc_parser::{ParseOptions, parse_to_serde_value};
use serde_json::Value;
use std::{
    io::{Error as IOError, ErrorKind, Result as IOResult},
    str,
};
use ty_preferences::DeserializePrefs;

/// Reads a whole `.voxbenchconfig` as JSON with comments and trailing
/// commas. A file with no value holds an empty layer.
#[derive(Clone, Copy, Debug, Default)]
pub struct BenchLayerCodec;

impl DeserializePrefs<BenchLayer> for BenchLayerCodec {
    fn deserialize_prefs(&self, config: &[u8], _key: &str) -> IOResult<Option<BenchLayer>> {
        let invalid = |error| IOError::new(ErrorKind::InvalidData, error);

        let text = str::from_utf8(config).map_err(|error| invalid(error.to_string()))?;

        let options = ParseOptions {
            allow_comments: true,
            allow_loose_object_property_names: false,
            allow_trailing_commas: true,
            allow_missing_commas: false,
            allow_single_quoted_strings: false,
            allow_hexadecimal_numbers: false,
            allow_unary_plus_numbers: false,
        };

        let value: Option<Value> =
            parse_to_serde_value(text, &options).map_err(|error| invalid(error.to_string()))?;

        value
            .map_or_else(
                || Ok(BenchLayer::default()),
                |value| serde_json::from_value(value).map_err(|error| invalid(error.to_string())),
            )
            .map(Some)
    }
}
