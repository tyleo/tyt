use crate::long_name;
use serde_json::Value;
use ty_preferences::ProfileOrigin;

/// An option's value as a profile sets it.
#[derive(Clone, Debug, PartialEq)]
pub struct ProfileValue {
    /// The option's long name in camelCase.
    pub key: String,

    pub value: Value,

    /// The profile that holds the value.
    pub profile: String,

    /// Where the profile comes from.
    pub origin: ProfileOrigin,
}

impl ProfileValue {
    /// The long name of the option the value sets, such as `history-scale`
    /// for `historyScale`.
    pub fn long_name(&self) -> String {
        long_name(&self.key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A value at `key`.
    fn value(key: &str) -> ProfileValue {
        ProfileValue {
            key: key.to_owned(),
            value: Value::Bool(true),
            profile: "a".to_owned(),
            origin: ProfileOrigin::BuiltIn,
        }
    }

    #[test]
    fn a_key_in_camel_case_gives_its_long_name() {
        assert_eq!(value("historyScale").long_name(), "history-scale");
        assert_eq!(value("detail").long_name(), "detail");
    }
}
