use crate::{BViewBox, BoxLists, BoxWords, ViewBoxes};
use branded_id::{IdVec, UsizeId};
use bytemuck::Zeroable;

/// The lists of a scene that blooms, with unit boxes in a row along x and
/// two pages:
///
/// 1. Marched boxes whose low corners lie 8, 4, 2, and 6 m along x, on
///    pages 1, 0, 1, and 0. All but the second glow. The second crosses
///    another placement's box
/// 2. Solid boxes at 5 and 3 m on page 0. The second holds stray cells and
///    glows
/// 3. Glass boxes at 9 and 7 m on pages 0 and 1
///
/// A box's words hold its place in its list as its tile.
pub fn row_lists() -> BoxLists {
    BoxLists {
        marched: row(&[
            (8.0, 1, true),
            (4.0, 0, false),
            (2.0, 1, true),
            (6.0, 0, true),
        ]),
        solid: row(&[(5.0, 0, false), (3.0, 0, true)]),
        glass: row(&[(9.0, 0, false), (7.0, 1, false)]),
        crossing: flags(&[false, true, false, false]),
        stray: flags(&[false, true]),
        detail: None,
        pages: 2,
        glows: true,
    }
}

/// A list with a box for each of `boxes`: the x of its low corner, its
/// page, and whether it glows.
fn row(boxes: &[(f32, usize, bool)]) -> ViewBoxes {
    let mut list = ViewBoxes::default();

    for (tile, &(x, page, glow)) in (0..).zip(boxes) {
        list.bounds.push([x, 0.0, 0.0, x + 1.0, 1.0, 1.0]);
        list.page.push(UsizeId::from_usize(page));
        list.mirror.push(false);
        list.glow.push(glow);

        list.words.push(BoxWords {
            tile,
            ..BoxWords::zeroed()
        });
    }

    list
}

fn flags(flags: &[bool]) -> IdVec<BViewBox, bool> {
    IdVec::from_vec(flags.to_vec())
}
