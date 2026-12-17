use voxrender_bench_config::{DetailEntry, HistoryScaleEntry};

/// A part or a detail that a line holds still or hands to the Quest
/// gallery's budget.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BudgetKnob {
    /// The line holds the value still.
    Held(f64),

    /// The budget moves the value between its best rung, its start, and its
    /// least rung.
    Moved([f64; 3]),
}

impl BudgetKnob {
    /// The value at the best rung, at the start, and at the least rung.
    pub fn rungs(self) -> [f64; 3] {
        match self {
            BudgetKnob::Held(value) => [value; 3],
            BudgetKnob::Moved(rungs) => rungs,
        }
    }

    /// The value at the start.
    pub fn start(self) -> f64 {
        self.rungs()[1]
    }
}

impl From<DetailEntry> for BudgetKnob {
    fn from(entry: DetailEntry) -> Self {
        match entry {
            DetailEntry::Budget { rungs } => BudgetKnob::Moved(rungs.map(f64::from)),
            DetailEntry::Held { pixels } => BudgetKnob::Held(pixels.into()),
        }
    }
}

impl From<HistoryScaleEntry> for BudgetKnob {
    fn from(entry: HistoryScaleEntry) -> Self {
        match entry {
            HistoryScaleEntry::Budget { rungs } => BudgetKnob::Moved(rungs.map(f64::from)),
            HistoryScaleEntry::Held { part } => BudgetKnob::Held(part.into()),
        }
    }
}
