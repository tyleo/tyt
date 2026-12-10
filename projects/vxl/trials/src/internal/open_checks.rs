use regex::Regex;

/// The check lines a voxelize `report` leaves open, from its first
/// `check <n> lines` line.
pub fn open_checks(report: &str) -> usize {
    let check = Regex::new(r"(?m)^check\s+(\d+) lines?").expect("the pattern compiles");

    check
        .captures(report)
        .and_then(|captures| captures[1].parse().ok())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use crate::open_checks;

    #[test]
    fn the_first_check_line_counts() {
        assert_eq!(
            open_checks("voxels 10\ncheck   3 lines\ncheck 9 lines\n"),
            3
        );
        assert_eq!(open_checks("check 1 line\n"), 1);
        assert_eq!(open_checks("voxels 10\n"), 0);
    }
}
