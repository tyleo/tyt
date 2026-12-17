use crate::{
    BTilePlacement, BoxGrid, FillCasters, LitFill, LitLayout, StillMap, TILE, TileScene,
    storage_words, to_word,
};
use branded_id::UsizeId;
use std::{mem, sync::Mutex};
use ty_math::{TyMatrix4x4F64, TyTransformF64, TyVector3F64, TyVector3U32};
use wgpu::{
    BindGroup, Buffer, BufferDescriptor, BufferUsages, CommandEncoder, ComputePassDescriptor,
    Device, PipelineCache, Queue,
    util::{BufferInitDescriptor, DeviceExt},
};

/// The refill of a view's corner shadows where its movers cast them or
/// take them. Each frame that a mover moves, the refill fills the record
/// cells of each mover's tiles and of each still tile a mover shadows before
/// or after the move.
///
/// A still tile's words as the view filled them hold the shadows of the
/// still placements alone. The first refill of a still tile keeps those
/// words as its base. Each refill then casts from the corners its base
/// leaves lit through the movers alone.
///
/// A mover's corner reads a [`StillMap`] first. A corner the map shows lit
/// walks the movers alone, and a corner it shows dark walks none.
pub struct MoverFill {
    fill: LitFill,

    /// Each placed tile of the scene.
    tiles: Vec<FilledTile>,

    /// A grid over the still tiles' boxes along the light's first two
    /// axes, and each of its boxes' place in `tiles`.
    grid: BoxGrid,
    still: Vec<usize>,

    /// Each mover's placement, the cells its grid spans, the places of its
    /// tiles in `tiles`, and its box along the light's axes at the last
    /// refill.
    movers: Vec<(UsizeId<BTilePlacement>, TyVector3U32, Vec<usize>, Span)>,

    /// What each page's refill reads and writes.
    pages: Vec<PageFill>,

    /// The still map's words, then the still tiles' base words, and the
    /// bytes they take.
    bases: Buffer,
    based: u64,

    /// The words of `lit_fill.wgsl`'s `Fill` that place the still map, and
    /// the span of the casters it holds.
    map: [u32; 20],
    map_size: u32,

    /// The copies into `bases` that the next encode takes and makes.
    pending: Mutex<BaseCopies>,

    /// The tiles the last refill filled only where an eye could see, in
    /// order.
    seen: Vec<usize>,

    /// Room the refill works in.
    found: Vec<u32>,
    filled: Vec<usize>,
    refill: Vec<(usize, bool)>,
}

/// One placed tile's record cells.
struct FilledTile {
    placement: UsizeId<BTilePlacement>,

    corner: TyVector3U32,

    /// The corner past the tile's last cell in its grid.
    end: TyVector3U32,

    /// The tile's cells' indices in the tile, and the word in its page's
    /// `lit` of the first.
    cells: Vec<u16>,
    first: u32,

    page: usize,

    /// The tile's box along the light's axes.
    span: Span,

    /// The cells of its object a cell of the tile spans.
    size: u32,

    /// The place in `bases` of a still tile's first base word, once a
    /// refill has kept them.
    base: Option<u32>,
}

/// Copies into a refill's base words ahead of the refill.
#[derive(Default)]
struct BaseCopies {
    /// The buffer of base words that the last encode copied into, where
    /// `bases` has outgrown it since.
    outgrown: Option<Buffer>,

    /// Each still tile's first words: its page, the byte of its first word
    /// there, the byte of its first base word, and the bytes.
    tiles: Vec<(usize, u64, u64, u64)>,
}

/// The buffers of one page's refill.
struct PageFill {
    /// `lit_fill.wgsl`'s `Fill`.
    frame: Buffer,

    tiles: Buffer,

    recorded: Buffer,

    /// The view's words of the page.
    lit: Buffer,

    bind_group: BindGroup,

    /// The cells the next refill fills.
    cells: u32,
}

/// The low and high corners of a box along a light's axes.
type Span = (TyVector3F64, TyVector3F64);

/// The base words a refill first has room for.
const BASE_ROOM: u64 = 1 << 14;

/// A buffer of `words` base words.
fn base_buffer(device: &Device, words: u64) -> Buffer {
    device.create_buffer(&BufferDescriptor {
        label: Some("mover fill bases"),
        size: words * 4,
        usage: BufferUsages::STORAGE | BufferUsages::COPY_SRC | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

impl MoverFill {
    /// The refill of each page's lit words in `lit` under a light along the
    /// unit `toward`.
    ///
    /// # Arguments
    ///
    /// 1. `layout`: how the pages lay out the lit words of `tiles`
    /// 2. `still_map`: the map of the still placements' cells under the
    ///    light
    pub fn new(
        device: &Device,
        cache: Option<&PipelineCache>,
        tiles: &TileScene,
        layout: &LitLayout,
        lit: &[Buffer],
        toward: TyVector3F64,
        still_map: &StillMap,
    ) -> Self {
        let movers = &tiles.movers;

        assert!(
            layout.tints.is_none(),
            "a scene that holds movers holds no material that passes light"
        );

        let fill = LitFill::new(device, cache, tiles, toward);
        let mut filled = Vec::new();

        for (page, placed) in layout.placed.iter().enumerate() {
            for &placement in placed {
                let transform = &tiles.placements[placement].transform;
                let object = &tiles.objects[tiles.placements[placement].object];
                let mut first = layout.places[placement];

                for tile in &object.masks.tiles {
                    let end = (tile.corner + TILE).min(object.bounds);

                    first += layout.heads;

                    filled.push(FilledTile {
                        placement,
                        corner: tile.corner,
                        end,
                        cells: tile.recorded.clone(),
                        first,
                        page,
                        span: fill.span_of(transform, tile.corner, end),
                        size: object.span,
                        base: None,
                    });

                    first += to_word(tile.recorded.len());
                }
            }
        }

        let moving = |tile: &FilledTile| movers.contains(&tile.placement);
        let still: Vec<usize> = (0..filled.len())
            .filter(|&at| !moving(&filled[at]))
            .collect();

        // The grid holds the still tiles' boxes across the light.
        let flat = |(low, high): Span| (low.with_z(0.0), high.with_z(0.0));
        let grid = BoxGrid::new(
            &still
                .iter()
                .map(|&at| flat(filled[at].span))
                .collect::<Vec<_>>(),
        );

        let movers = (movers.iter())
            .map(|&placement| {
                let held = (0..filled.len())
                    .filter(|&at| filled[at].placement == placement)
                    .collect();

                let bounds = tiles.objects[tiles.placements[placement].object].bounds;

                (placement, bounds, held, fill.spans()[placement.to_usize()])
            })
            .collect();

        let based = (still_map.words.len() * 4) as u64;
        let mut base_words = still_map.words.clone();

        base_words.resize(still_map.words.len() + BASE_ROOM as usize, 0);

        let bases = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("mover fill bases"),
            contents: bytemuck::cast_slice(&base_words),
            usage: BufferUsages::STORAGE | BufferUsages::COPY_SRC | BufferUsages::COPY_DST,
        });

        let floats = |values: [f64; 3]| values.map(|value| (value as f32).to_bits());
        let [u, v] = still_map.low;
        let mut map = [0; 20];

        map[..3].copy_from_slice(&floats([u, v, 1.0 / still_map.side]));
        map[4..6].copy_from_slice(&[still_map.width, still_map.height]);

        for (at, axis) in still_map.axes.iter().enumerate() {
            map[8 + 4 * at..11 + 4 * at].copy_from_slice(&floats(axis.to_array()));
        }

        let pages = (lit.iter())
            .map(|lit| {
                let frame = device.create_buffer(&BufferDescriptor {
                    label: Some("mover fill frame"),
                    size: (LitFill::FRAME_WORDS * 4) as u64,
                    usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                });

                let tiles = storage_words(device, "mover fill tiles", &[], 8);
                let recorded = storage_words(device, "mover fill record cells", &[], 8);

                PageFill {
                    bind_group: fill.bind_group(
                        device,
                        &frame,
                        &tiles,
                        &recorded,
                        lit,
                        Some(&bases),
                    ),
                    frame,
                    tiles,
                    recorded,
                    lit: lit.clone(),
                    cells: 0,
                }
            })
            .collect();

        MoverFill {
            fill,
            tiles: filled,
            grid,
            still,
            movers,
            pages,
            bases,
            based,
            map,
            map_size: still_map.size,
            pending: Mutex::default(),
            seen: Vec::new(),
            found: Vec::new(),
            filled: Vec::new(),
            refill: Vec::new(),
        }
    }

    /// Readies the refill for movers that moved from where they stood at
    /// the last update to where `placements` places their grids. The refill
    /// fills only the faces `eyes` can see. A tile it filled so fills whole
    /// once it leaves the refill. Where none `moved` and no tile leaves, the
    /// next refill fills nothing.
    pub fn update(
        &mut self,
        device: &Device,
        queue: &Queue,
        placements: &[(TyTransformF64, TyMatrix4x4F64)],
        moved: bool,
        eyes: [TyVector3F64; 2],
    ) {
        self.filled.clear();

        for (placement, bounds, held, last) in self.movers.iter_mut().filter(|_| moved) {
            let (transform, _) = &placements[placement.to_usize()];

            self.fill.move_to(queue, *placement, *bounds, transform);

            let now = self.fill.spans()[placement.to_usize()];

            for at in held.iter().copied() {
                let tile = &mut self.tiles[at];

                tile.span = self.fill.span_of(transform, tile.corner, tile.end);
                self.filled.push(at);
            }

            // The still tiles the mover shadows before or after the move.
            for span in [*last, now] {
                let (low, high) = span;

                self.grid
                    .near(low.with_z(0.0), high.with_z(0.0), &mut self.found);

                let shadowed = (self.found.iter())
                    .map(|&index| self.still[index as usize])
                    .filter(|&at| LitFill::can_shadow(span, self.tiles[at].span));

                self.filled.extend(shadowed);
            }

            *last = now;
        }

        self.filled.sort_unstable();
        self.filled.dedup();

        let whole = (self.seen.iter())
            .filter(|&at| self.filled.binary_search(at).is_err())
            .map(|&at| (at, false));

        self.refill.clear();
        self.refill.extend(whole);
        self.refill.extend(self.filled.iter().map(|&at| (at, true)));
        self.refill
            .sort_unstable_by_key(|&(at, _)| (self.tiles[at].page, at));

        mem::swap(&mut self.seen, &mut self.filled);

        if self.refill.is_empty() {
            for fill in &mut self.pages {
                fill.cells = 0;
            }

            return;
        }

        let pending = (self.pending.get_mut()).expect("no refill panics with its copies held");

        // A still tile's first refill keeps its words as its base.
        for &(at, _) in &self.refill {
            let tile = &mut self.tiles[at];

            if tile.base.is_some() || self.fill.moves(tile.placement) {
                continue;
            }

            let bytes = (tile.cells.len() * 4) as u64;

            (pending.tiles).push((tile.page, u64::from(tile.first) * 4, self.based, bytes));
            tile.base = Some(to_word((self.based / 4) as usize));
            self.based += bytes;
        }

        let room = self.bases.size();
        let outgrown = self.based > room;

        // A grown buffer takes all the words of the last one an encode
        // copied into.
        if outgrown {
            let grown = base_buffer(device, self.based.max(room) / 4 * 2);
            let last = mem::replace(&mut self.bases, grown);

            pending.outgrown.get_or_insert(last);
        }

        for (page, fill) in self.pages.iter_mut().enumerate() {
            let mut tile_words: Vec<u32> = Vec::new();
            let mut casters: Vec<u32> = Vec::new();
            let mut recorded: Vec<u32> = Vec::new();

            let held = (self.refill.iter())
                .map(|&(at, seen)| (&self.tiles[at], seen))
                .filter(|(tile, _)| tile.page == page);

            for (index, (tile, seen)) in (0u32..).zip(held) {
                let first = casters.len();

                // A still tile's base holds its still casters' shadows. A
                // mover's tile lists its still casters first.
                let (low, high) = tile.span;

                if tile.base.is_none() {
                    (self.fill).casters_of(low, high, tile.size, FillCasters::Still, &mut casters);
                }

                let still = casters.len() - first;

                (self.fill).casters_of(low, high, tile.size, FillCasters::Moving, &mut casters);

                let mapped = tile.base.is_none() && tile.size == self.map_size;
                let flags =
                    if seen { LitFill::SEEN } else { 0 } | if mapped { LitFill::MAPPED } else { 0 };

                tile_words.extend([
                    tile.corner.x,
                    tile.corner.y,
                    tile.corner.z,
                    to_word(tile.placement.to_usize()),
                    to_word(first),
                    to_word(casters.len() - first),
                    tile.first,
                    to_word(recorded.len()),
                    tile.base.unwrap_or(LitFill::NO_BASE),
                    flags,
                    to_word(still),
                    0,
                ]);

                recorded.extend(tile.cells.iter().map(|&cell| index << 12 | u32::from(cell)));
            }

            fill.cells = to_word(recorded.len());

            let casters_at = to_word(tile_words.len());

            tile_words.extend(casters);

            assert!(
                fill.cells.div_ceil(64) <= u32::from(u16::MAX),
                "a refill's cells take one dispatch"
            );

            let mut grown = false;

            for (buffer, words, label) in [
                (&mut fill.tiles, &tile_words, "mover fill tiles"),
                (&mut fill.recorded, &recorded, "mover fill record cells"),
            ] {
                let bytes = (words.len() * 4) as u64;

                if bytes > buffer.size() {
                    *buffer = device.create_buffer(&BufferDescriptor {
                        label: Some(label),
                        size: bytes.max(2 * buffer.size()),
                        usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
                        mapped_at_creation: false,
                    });

                    grown = true;
                }

                if !words.is_empty() {
                    queue.write_buffer(buffer, 0, bytemuck::cast_slice(words));
                }
            }

            if grown || outgrown {
                fill.bind_group = self.fill.bind_group(
                    device,
                    &fill.frame,
                    &fill.tiles,
                    &fill.recorded,
                    &fill.lit,
                    Some(&self.bases),
                );
            }

            let eyes = eyes.map(|eye| eye.to_array().map(|value| (value as f32).to_bits()));
            let mut frame = [0; LitFill::FRAME_WORDS];

            frame[..4].copy_from_slice(&[fill.cells, 0, 0, casters_at]);
            frame[4..7].copy_from_slice(&eyes[0]);
            frame[8..11].copy_from_slice(&eyes[1]);
            frame[12..].copy_from_slice(&self.map);

            queue.write_buffer(&fill.frame, 0, bytemuck::cast_slice(&frame));
        }
    }

    /// Encodes the refill [`update`](Self::update) readied.
    pub fn encode(&self, encoder: &mut CommandEncoder) {
        let pending =
            mem::take(&mut *(self.pending.lock()).expect("no refill panics with its copies held"));

        if let Some(outgrown) = &pending.outgrown {
            encoder.copy_buffer_to_buffer(outgrown, 0, &self.bases, 0, outgrown.size());
        }

        for &(page, from, to, bytes) in &pending.tiles {
            encoder.copy_buffer_to_buffer(&self.pages[page].lit, from, &self.bases, to, bytes);
        }

        for fill in &self.pages {
            if fill.cells == 0 {
                continue;
            }

            let mut pass = encoder.begin_compute_pass(&ComputePassDescriptor {
                label: Some("mover fill"),
                timestamp_writes: None,
            });

            pass.set_pipeline(self.fill.pipeline());
            pass.set_bind_group(0, &fill.bind_group, &[]);
            pass.dispatch_workgroups(fill.cells.div_ceil(64), 1, 1);
        }
    }
}
