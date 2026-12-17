use crate::{Gpu, LitFill, LitLayout, Result, SavedPipelines, TileMasks, TileScene};
use ty_math::TyVector3F64;
use voxrender::RenderLight;
use wgpu::{
    Buffer, BufferUsages,
    util::{BufferInitDescriptor, DeviceExt},
};

/// A record cell's lit corners, or a glass cell's light, where every corner
/// and surface is lit.
const LIT: u32 = 0xffffff;

/// `box_view.wgsl`'s `lit` for each page of `layout`, which lays out
/// `tiles`' lit words. A record cell's word holds its material's place
/// among its tile's in the high 8 bits. The low bits take the corner
/// shadows of a sun along the unit `toward`, which the GPU fills. Without
/// `toward`, a sun lights every corner and glass surface, and a scene with
/// no sun lights none. The tiles' heads point at their lamps' words. The
/// words past the tints are left zero. Errors if waiting on the fill fails.
pub fn lit_buffers(
    gpu: &Gpu,
    tiles: &TileScene,
    layout: &LitLayout,
    toward: Option<TyVector3F64>,
) -> Result<Vec<Buffer>> {
    let Gpu { device, queue, .. } = gpu;
    let cache = gpu.pipelines.as_ref().map(SavedPipelines::cache);
    let fill = toward.map(|toward| LitFill::new(device, cache, tiles, toward));

    let sun = (tiles.lights.iter()).any(|light| matches!(light, RenderLight::Directional { .. }));
    let open = if sun { LIT } else { 0 };

    let first_corners = if fill.is_some() { 0 } else { open };

    (layout.placed.iter().zip(&layout.cells).enumerate())
        .map(|(at, (placed, &cells))| {
            let mut words: Vec<u32> = Vec::new();

            for &placement in placed {
                let object = &tiles.objects[tiles.placements[placement].object];

                for tile in &object.masks.tiles {
                    words.resize(words.len() + layout.heads as usize, 0);
                    words.extend(
                        (tile.entries.iter()).map(|&entry| u32::from(entry) << 24 | first_corners),
                    );
                }
            }

            if let Some(lamps) = &layout.lamps {
                lamps.write_heads(at, &mut words);
            }

            let Some(fill) = &fill else {
                words.resize(cells as usize, open);
                words.resize(layout.words(at) as usize, 0);

                return Ok(device.create_buffer_init(&BufferInitDescriptor {
                    label: Some("view lit corners"),
                    contents: bytemuck::cast_slice(&words),
                    usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
                }));
            };

            words.resize((cells + TileMasks::SPARE) as usize, 0);

            let page = fill.page(
                device,
                tiles,
                placed,
                layout.tints,
                layout.heads,
                layout.words(at),
            );

            // A placement with no glass tile takes the fill's word for
            // where its first would lie.
            let firsts: Vec<_> = (placed.iter())
                .map(|&placement| layout.places[placement])
                .collect();
            let glass_firsts: Vec<_> = (placed.iter().zip(&page.glass_places))
                .map(|(&placement, &place)| {
                    let firsts = layout.glass[placement].as_slice();

                    firsts.first().copied().unwrap_or(place)
                })
                .collect();

            assert_eq!(
                (&page.places, &page.glass_places),
                (&firsts, &glass_firsts),
                "the fill lays out the view's words"
            );

            queue
                .ungated()
                .write_buffer(&page.lit, 0, bytemuck::cast_slice(&words));
            page.fill(device, queue)?;

            Ok(page.lit)
        })
        .collect()
}
