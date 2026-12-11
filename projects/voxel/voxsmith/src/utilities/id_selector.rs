use crate::{Error, Result};
use branded_id::{RangeInclusiveExt, U32Id};
use std::{fmt, ops::RangeInclusive};

/// Selects a document's `TBrand` entries by id: every entry (`*`), one id
/// (`#`), or an inclusive id range (`#-#`). The default selects every entry.
pub struct IdSelector<TBrand> {
    /// The selected ids, or `None` for every entry.
    range: Option<RangeInclusive<U32Id<TBrand>>>,
}

impl<TBrand> IdSelector<TBrand> {
    /// Selects every entry.
    pub fn all() -> Self {
        Self { range: None }
    }

    /// Selects the entry `id`.
    pub fn id(id: U32Id<TBrand>) -> Self {
        Self {
            range: Some(id..=id),
        }
    }

    /// Selects the entries `range` spans. Errors when its start comes after
    /// its end.
    pub fn range(range: RangeInclusive<U32Id<TBrand>>) -> Result<Self> {
        if range.start() > range.end() {
            return Err(Error::invalid(format!(
                "range start {} is greater than its end {}",
                range.start(),
                range.end()
            )));
        }

        Ok(Self { range: Some(range) })
    }

    /// Whether the selector selects every entry.
    pub fn is_all(&self) -> bool {
        self.range.is_none()
    }

    /// Whether the selector selects the entry `id`.
    pub fn contains(&self, id: U32Id<TBrand>) -> bool {
        let Some(range) = &self.range else {
            return true;
        };

        range.contains(&id)
    }

    /// The ids the selector names, or `None` when it selects every entry.
    pub fn as_range(&self) -> Option<&RangeInclusive<U32Id<TBrand>>> {
        self.range.as_ref()
    }

    /// The first id the selector names that `is_live` rejects. `None` when
    /// every named id is live or the selector selects every entry.
    pub(crate) fn first_missing(
        &self,
        is_live: impl Fn(U32Id<TBrand>) -> bool,
    ) -> Option<U32Id<TBrand>> {
        let range = self.range.clone()?;

        range.into_id_range().find(|&id| !is_live(id))
    }
}

impl<TBrand> Clone for IdSelector<TBrand> {
    fn clone(&self) -> Self {
        Self {
            range: self.range.clone(),
        }
    }
}

impl<TBrand> fmt::Debug for IdSelector<TBrand> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_tuple("IdSelector").field(&self.range).finish()
    }
}

impl<TBrand> Default for IdSelector<TBrand> {
    fn default() -> Self {
        Self::all()
    }
}

impl<TBrand> Eq for IdSelector<TBrand> {}

impl<TBrand> PartialEq for IdSelector<TBrand> {
    fn eq(&self, other: &Self) -> bool {
        self.range == other.range
    }
}

#[cfg(test)]
mod tests {
    use crate::utilities::IdSelector;
    use branded_id::U32Id;

    struct BEntry;

    fn id(value: u32) -> U32Id<BEntry> {
        U32Id::from_u32(value)
    }

    #[test]
    fn each_form_contains_its_ids_alone() {
        assert!(IdSelector::all().contains(id(0)));
        assert!(IdSelector::all().contains(U32Id::<BEntry>::MAX));

        assert!(IdSelector::id(id(5)).contains(id(5)));
        assert!(!IdSelector::id(id(5)).contains(id(6)));

        let range = IdSelector::range(id(2)..=id(4)).unwrap();
        assert!(range.contains(id(2)) && range.contains(id(4)));
        assert!(!range.contains(id(1)) && !range.contains(id(5)));
    }

    #[test]
    fn a_reversed_range_errors() {
        assert_eq!(
            IdSelector::range(id(5)..=id(2)).unwrap_err().to_string(),
            "range start 5 is greater than its end 2"
        );
    }
}
