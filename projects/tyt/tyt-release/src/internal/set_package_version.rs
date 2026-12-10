use crate::{Error, Result};
use toml_edit::{DocumentMut, Item, Value};

/// The manifest `text` with its `[package]` version set to `version`, keeping
/// its formatting.
pub fn set_package_version(text: &str, version: &str) -> Result<String> {
    let mut document: DocumentMut = text.parse()?;

    let Some(Item::Value(value)) = document
        .get_mut("package")
        .and_then(|package| package.get_mut("version"))
    else {
        return Err(Error::Release(
            "the manifest has no [package] version".to_string(),
        ));
    };

    set_string(value, version);

    Ok(document.to_string())
}

/// Sets `value` to the string `text`, keeping its surrounding whitespace and
/// comments.
fn set_string(value: &mut Value, text: &str) {
    let decor = value.decor().clone();
    *value = Value::from(text);
    *value.decor_mut() = decor;
}

#[cfg(test)]
mod tests {
    use crate::set_package_version;

    #[test]
    fn sets_only_the_package_version() {
        let text = "[package]\nname = \"a\"\nversion = \"0.1.0\" # kept\n\n[dependencies]\nb = { version = \"0.1.0\" }\n";

        assert_eq!(
            set_package_version(text, "0.2.0").unwrap(),
            "[package]\nname = \"a\"\nversion = \"0.2.0\" # kept\n\n[dependencies]\nb = { version = \"0.1.0\" }\n"
        );
    }
}
