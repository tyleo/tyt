use crate::{Result, trial_error};

/// The edge and top-left corner of view `index` on a review sheet `width` by
/// `height` pixels, which tiles its views three to a row with a border between
/// them.
pub fn sheet_tile(width: i64, height: i64, index: usize) -> Result<(i64, i64, i64)> {
    let border = 2 * width - 3 * height;
    let tile = (width - 2 * border).div_euclid(3);

    if border < 0 || 3 * tile + 2 * border != width {
        return Err(trial_error(format!(
            "a sheet at {width}x{height} is no five-view review sheet"
        )));
    }

    let index = index as i64;

    Ok((
        tile,
        index % 3 * (tile + border),
        index / 3 * (tile + border),
    ))
}

#[cfg(test)]
mod tests {
    use crate::sheet_tile;

    #[test]
    fn views_sit_three_to_a_row() {
        // Tiles of 600 with a border of 4: 3 * 600 + 2 * 4 wide, 2 * 600 + 4 high.
        assert_eq!(sheet_tile(1808, 1204, 0).unwrap(), (600, 0, 0));
        assert_eq!(sheet_tile(1808, 1204, 2).unwrap(), (600, 1208, 0));
        assert_eq!(sheet_tile(1808, 1204, 4).unwrap(), (600, 604, 604));
    }

    #[test]
    fn another_shape_errors() {
        assert!(sheet_tile(1000, 1000, 0).is_err());
    }
}
