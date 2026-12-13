use crate::float_in_domain;

/// Whether every component of a float vector is within the float value domain.
pub fn floats_in_domain<const N: usize>(components: &[f64; N]) -> bool {
    components.iter().all(float_in_domain)
}
