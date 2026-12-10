/// The path of the crate `name` in the crates.io sparse index.
pub fn index_path(name: &str) -> String {
    let lower = name.to_lowercase();

    match lower.len() {
        1 => format!("1/{lower}"),
        2 => format!("2/{lower}"),
        3 => format!("3/{}/{lower}", &lower[..1]),
        _ => format!("{}/{}/{lower}", &lower[..2], &lower[2..4]),
    }
}

#[cfg(test)]
mod tests {
    use crate::index_path;

    #[test]
    fn nests_by_name_length() {
        assert_eq!(index_path("a"), "1/a");
        assert_eq!(index_path("ab"), "2/ab");
        assert_eq!(index_path("vxl"), "3/v/vxl");
        assert_eq!(index_path("Tyt-Dev"), "ty/t-/tyt-dev");
    }
}
