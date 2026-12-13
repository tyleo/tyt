/// The long name of the option a profile's `key` sets, such as
/// `history-scale` for `historyScale`.
pub fn long_name(key: &str) -> String {
    let mut long = String::new();

    for c in key.chars() {
        if c.is_ascii_uppercase() {
            long.push('-');
            long.push(c.to_ascii_lowercase());
        } else {
            long.push(c);
        }
    }

    long
}
