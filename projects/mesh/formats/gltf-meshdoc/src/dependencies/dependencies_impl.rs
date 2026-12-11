use crate::{DecodeBase64, EncodeBase64};
use base64::{Engine, engine::general_purpose::STANDARD};

/// The dependencies the `impl` feature provides.
#[derive(Clone, Copy, Debug, Default)]
pub struct DependenciesImpl;

impl DecodeBase64 for DependenciesImpl {
    fn decode_base64(&self, text: &str) -> Result<Vec<u8>, String> {
        STANDARD.decode(text).map_err(|error| error.to_string())
    }
}

impl EncodeBase64 for DependenciesImpl {
    fn encode_base64(&self, bytes: &[u8]) -> String {
        STANDARD.encode(bytes)
    }
}
