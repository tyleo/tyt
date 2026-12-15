use serde::Deserialize;
use voxsmith::operations::sdf_doc::MOST_TILE;

/// The cells along each edge of a tile, 1 to [`MOST_TILE`].
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "u32")]
pub struct TileEdge(pub(crate) u32);

impl TryFrom<u32> for TileEdge {
    type Error = String;

    /// Accepts 1 to [`MOST_TILE`] cells.
    fn try_from(cells: u32) -> Result<Self, Self::Error> {
        if !(1..=MOST_TILE).contains(&cells) {
            return Err(format!("a tile spans 1 to {MOST_TILE} cells, not {cells}"));
        }

        Ok(TileEdge(cells))
    }
}
