/// How the Quest gallery's budget holds its time on the GPU.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BudgetSettings {
    /// The milliseconds of GPU time the budget aims a frame at.
    pub gpu_aim: f64,

    /// The late frames that cut the budget and the last frames it watches
    /// for them, where late frames cut it.
    pub late: Option<[usize; 2]>,
}
