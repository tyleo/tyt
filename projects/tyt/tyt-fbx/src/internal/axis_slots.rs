use std::array;

/// Resolves one transform kind's x, y, and z slots: each per-axis flag, else
/// the kind's three-value flag, else the three values at `offset` in the
/// full-transform flag. Clap keeps the three sources mutually exclusive.
pub fn axis_slots(
    axes: [Option<f64>; 3],
    triple: Option<&[f64]>,
    xfm: Option<&[f64]>,
    offset: usize,
) -> [Option<f64>; 3] {
    let all = triple.or(xfm.map(|xfm| &xfm[offset..]));
    array::from_fn(|axis| axes[axis].or(all.map(|all| all[axis])))
}
