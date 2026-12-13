use crate::int_in_domain;

/// Whether every component of an int vector is within the int value domain.
pub fn ints_in_domain<const N: usize>(components: &[i64; N]) -> bool {
    components.iter().all(int_in_domain)
}
