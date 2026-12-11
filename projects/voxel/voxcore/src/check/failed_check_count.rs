use crate::check::VoxCheck;

/// How many of `checks` failed.
pub fn failed_check_count(checks: &[VoxCheck]) -> usize {
    checks
        .iter()
        .filter(|check| check.status.is_failed())
        .count()
}
