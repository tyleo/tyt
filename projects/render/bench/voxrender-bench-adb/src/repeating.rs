/// A program that runs over and over until the repetition drops.
pub struct Repeating {
    _source: Box<dyn Send>,
}

impl Repeating {
    /// A repetition that keeps `source` until it drops. Dropping `source`
    /// ends the repetition, and waits out a run under way.
    pub fn new(source: impl Send + 'static) -> Self {
        Repeating {
            _source: Box::new(source),
        }
    }
}
