use crate::BVoxValuePool;
use branded_id::U32Id;

/// One property in a [`VoxPalette`](crate::VoxPalette).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VoxProperty {
    /// The property name: a neutral free string. A consumer ignores names it
    /// does not recognize.
    pub name: String,

    /// The value pool this property's materials draw values from.
    pub value_pool_id: U32Id<BVoxValuePool>,
}
