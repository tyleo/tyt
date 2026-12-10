use crate::Result;
use toml_edit::{DocumentMut, Item, TableLike, Value};

/// The dependency tables a manifest can hold at one level.
const DEPENDENCY_TABLES: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];

/// The manifest `text` with every requirement on `name` set to `version`,
/// keeping its formatting. It covers the dependency tables at the top, under
/// `[workspace]`, and under each `[target]`.
pub fn set_requirement(text: &str, name: &str, version: &str) -> Result<String> {
    let mut document: DocumentMut = text.parse()?;

    set_in_tables(document.as_table_mut(), name, version);

    if let Some(workspace) = document
        .get_mut("workspace")
        .and_then(Item::as_table_like_mut)
    {
        set_in_tables(workspace, name, version);
    }

    if let Some(targets) = document.get_mut("target").and_then(Item::as_table_like_mut) {
        for (_, target) in targets.iter_mut() {
            if let Some(target) = target.as_table_like_mut() {
                set_in_tables(target, name, version);
            }
        }
    }

    Ok(document.to_string())
}

/// Sets the requirement on `name` in each dependency table of `parent`.
fn set_in_tables(parent: &mut dyn TableLike, name: &str, version: &str) {
    for key in DEPENDENCY_TABLES {
        let Some(table) = parent.get_mut(key).and_then(Item::as_table_like_mut) else {
            continue;
        };

        let Some(item) = table.get_mut(name) else {
            continue;
        };

        match item {
            Item::Value(Value::String(_)) => {
                let value = item.as_value_mut().expect("the item is a value");
                set_string(value, version);
            }

            _ => {
                if let Some(Item::Value(value)) = item
                    .as_table_like_mut()
                    .and_then(|dependency| dependency.get_mut("version"))
                {
                    set_string(value, version);
                }
            }
        }
    }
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
    use crate::set_requirement;

    #[test]
    fn sets_every_form_of_requirement() {
        let text = "[package]\nname = \"a\"\nversion = \"0.1.0\"\n\n[dependencies]\nb = \"0.1.0\"\nc = { version = \"0.1.0\", optional = true }\n\n[dev-dependencies.b]\nversion = \"0.1.0\"\n\n[target.'cfg(unix)'.build-dependencies]\nb = { version = \"0.1.0\" }\n";

        assert_eq!(
            set_requirement(text, "b", "0.2.0").unwrap(),
            "[package]\nname = \"a\"\nversion = \"0.1.0\"\n\n[dependencies]\nb = \"0.2.0\"\nc = { version = \"0.1.0\", optional = true }\n\n[dev-dependencies.b]\nversion = \"0.2.0\"\n\n[target.'cfg(unix)'.build-dependencies]\nb = { version = \"0.2.0\" }\n"
        );
    }

    #[test]
    fn leaves_a_manifest_without_the_crate_unchanged() {
        let text =
            "[package]\nname = \"a\"\nversion = \"0.1.0\"\n\n[dependencies]\nc = \"0.1.0\"\n";

        assert_eq!(set_requirement(text, "b", "0.2.0").unwrap(), text);
    }
}
