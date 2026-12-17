use crate::{BViewPage, BoxWords, PlacedBox};
use branded_id::UsizeId;

/// What a [`ViewMovers`](crate::ViewMovers) takes of a view's sorted marched
/// boxes.
pub struct SortedBoxes {
    /// The boxes as placed, with their words, whether each crosses another
    /// sorted box, their pages, and their mirror flags.
    pub marched: Vec<PlacedBox>,
    pub words: Vec<BoxWords>,
    pub crossed: Vec<bool>,
    pub pages: Vec<UsizeId<BViewPage>>,
    pub mirrors: Vec<bool>,
}
