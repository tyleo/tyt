use crate::{BTileObject, BViewPage, Error, Result, TileMasks, TileScene, to_word};
use branded_id::{IdVec, UsizeId};
use wgpu::{Buffer, BufferDescriptor, BufferUsages, Device};

/// The pages a view's objects fill, one after another. A page holds its
/// objects' tiles in one buffer and its placements' lit words in another,
/// each within what one storage binding holds.
pub struct ViewPages {
    /// The page that holds each of the scene's objects.
    pub of: IdVec<BTileObject, UsizeId<BViewPage>>,

    /// How many pages the scene fills, at least one.
    pub count: usize,
}

impl ViewPages {
    /// Deals `tiles`' objects into pages of `page_bytes` bytes. Errors if
    /// the objects that share a page pass one.
    ///
    /// # Arguments
    ///
    /// 1. `crossing`: each pair of objects whose boxes share space. They
    ///    take one page, because a fragment that marches a box of another
    ///    placement reads that box's tile
    /// 2. `tinted`: whether a page's lit words take half a binding and
    ///    leave the rest to their tints
    pub fn new(
        tiles: &TileScene,
        crossing: impl IntoIterator<Item = [UsizeId<BTileObject>; 2]>,
        page_bytes: u64,
        tinted: bool,
    ) -> Result<Self> {
        // How many times each object is placed.
        let objects = tiles.objects.as_slice();
        let mut placed = vec![0; objects.len()];

        for placement in &tiles.placements {
            placed[placement.object.to_usize()] += 1;
        }

        // Each object's words of tiles, and its placements' lit words.
        let sizes: Vec<(usize, usize)> = (objects.iter().zip(&placed))
            .map(|(object, placed)| {
                let masks = &object.masks;
                let records: usize = masks.tiles.iter().map(|tile| tile.recorded.len()).sum();
                let glass: usize = object.glass.tiles.iter().map(|tile| tile.cells.len()).sum();

                (
                    masks.words.len() + object.glass.words.len(),
                    (records + glass) * placed,
                )
            })
            .collect();

        // Each object's group, as the first of the objects it shares a page
        // with.
        let mut group: Vec<_> = (0..objects.len()).collect();

        for [a, b] in crossing {
            let (a, b) = (group[a.to_usize()], group[b.to_usize()]);

            if a != b {
                for joined in &mut group {
                    if *joined == a.max(b) {
                        *joined = a.min(b);
                    }
                }
            }
        }

        let group = &group;

        let members =
            |first: usize| (first..objects.len()).filter(move |&object| group[object] == first);

        let clear =
            |first: usize| members(first).all(|object| objects[object].glass.tiles.is_empty());

        // The objects come before their coarser copies, finest first, so a
        // view of copies alone draws from the pages that hold them. Among
        // the objects of one size, those that hold glass come first. Glass
        // draws farthest first, in a run for each stretch of boxes one page
        // holds. Glass on every page would start a run every few boxes.
        let mut firsts: Vec<_> = (0..objects.len())
            .filter(|&object| group[object] == object)
            .collect();

        firsts.sort_by_key(|&first| (objects[first].span, clear(first)));

        let most = (page_bytes / 4) as usize;
        let most_lit = (if tinted { most / 2 } else { most }) - TileMasks::SPARE as usize;
        let mut of = vec![UsizeId::from_usize(0); objects.len()];
        let mut filled = (0, 0);
        let mut count = 1;

        for first in firsts {
            let (bits, lit) = members(first).fold((0, 0), |(bits, lit), object| {
                (bits + sizes[object].0, lit + sizes[object].1)
            });

            if bits > most || lit > most_lit {
                return Err(Error::Page {
                    bytes: 4 * bits.max(lit * if tinted { 2 } else { 1 }) as u64,
                    most: page_bytes,
                });
            }

            if filled.0 + bits > most || filled.1 + lit > most_lit {
                count += 1;
                filled = (0, 0);
            }

            filled = (filled.0 + bits, filled.1 + lit);

            for object in members(first) {
                of[object] = UsizeId::from_usize(count - 1);
            }
        }

        Ok(ViewPages {
            of: IdVec::from_vec(of),
            count,
        })
    }

    /// `box_view.wgsl`'s `bits` for each page: each of its objects' mask
    /// words, then the object's glass tiles' words. Also returns where each
    /// object's words start in its page's.
    pub fn bits(
        &self,
        device: &Device,
        tiles: &TileScene,
    ) -> (Vec<Buffer>, IdVec<BTileObject, u32>) {
        let mut starts: Vec<u32> = vec![0; tiles.objects.len()];

        let buffers = (0..self.count)
            .map(|page| {
                let held: Vec<_> = (tiles.objects.iter().zip(&self.of).zip(0..))
                    .filter(|((_, of), _)| of.to_usize() == page)
                    .map(|((object, _), index)| (object, index))
                    .collect();

                let mut words = 0;

                for &(object, index) in &held {
                    starts[index] = to_word(words);
                    words += object.masks.words.len() + object.glass.words.len();
                }

                // A binding cannot be empty.
                let buffer = device.create_buffer(&BufferDescriptor {
                    label: Some("view bits"),
                    size: 4 * words.max(1) as u64,
                    usage: BufferUsages::STORAGE,
                    mapped_at_creation: true,
                });

                // Each object's words go straight to the buffer, where a
                // landscape's would not fit a second time. A page with no
                // word keeps the zero its buffer comes with.
                {
                    let mut bytes = buffer
                        .get_mapped_range_mut(..)
                        .expect("a buffer mapped at creation gives its bytes");
                    let mut at = 0;

                    for (object, _) in &held {
                        for words in [&object.masks.words, &object.glass.words] {
                            let words: &[u8] = bytemuck::cast_slice(words);

                            bytes.slice(at..at + words.len()).copy_from_slice(words);
                            at += words.len();
                        }
                    }
                }

                buffer.unmap();

                buffer
            })
            .collect();

        (buffers, IdVec::from_vec(starts))
    }
}

#[cfg(test)]
mod tests {
    use crate::{BTileObject, CellGrid, TileScene, ViewPages};
    use branded_id::UsizeId;
    use ty_math::{TyTransformF64, TyVector3U32};
    use voxrender::RenderMaterial;

    #[test]
    fn the_objects_that_hold_glass_share_the_first_pages() {
        let mut tiles = TileScene::new(true, false);

        // A material that passes no light, then one that passes it.
        tiles.opaque.extend([true, false]);
        tiles
            .materials
            .extend([RenderMaterial::default(), RenderMaterial::default()]);
        tiles.glass_materials.push(1);

        // A floor a tile wide, alone or under a layer of glass.
        let bounds = TyVector3U32::new(16, 2, 16);

        let floor = |glass: bool| CellGrid {
            bounds,
            cells: (0..16 * 2 * 16)
                .map(|cell| match cell / 16 % 2 {
                    0 => 1,
                    _ if glass => 2,
                    _ => 0,
                })
                .collect(),
        };

        let objects = [false, true, false, true].map(|glass| {
            let object = tiles.push_object(&floor(glass), [0; 3]).unwrap();

            tiles.place_object(object, TyTransformF64::IDENTITY);

            object
        });

        // A page that holds the two objects with glass and no third object.
        let words = |object: UsizeId<BTileObject>| {
            let object = &tiles.objects[object];

            object.masks.words.len() + object.glass.words.len()
        };

        let page_bytes = 4 * 2 * words(objects[1]) as u64;

        assert!(words(objects[0]) * 2 > words(objects[1]));

        let pages = ViewPages::new(&tiles, [], page_bytes, false).unwrap();
        let of = objects.map(|object| pages.of[object].to_usize());

        assert_eq!(of, [1, 0, 1, 0]);
        assert_eq!(pages.count, 2);
    }
}
