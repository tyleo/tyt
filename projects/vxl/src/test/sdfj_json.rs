use sdfj::{SDFJ_VERSION, SdfjFile, SdfjMain};
use serde_json::Value;

/// The JSON text of an empty `.sdfj` document after `edit` changes its
/// `main.runtimeState`.
pub fn sdfj_json(edit: impl FnOnce(&mut Value)) -> String {
    let empty = SdfjFile {
        version: SDFJ_VERSION,
        main: SdfjMain::default(),
    };
    let mut json = serde_json::to_value(empty).expect("an empty document writes as JSON");
    edit(&mut json["main"]["runtimeState"]);
    json.to_string()
}
