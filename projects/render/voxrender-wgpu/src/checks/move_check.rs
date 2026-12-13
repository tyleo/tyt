use crate::{BoxView, Error, Gpu, Result, TileScene, ViewOptions, view_image};
use branded_id::U32Id;
use ty_math::TyTransformF64;
use voxrender::{BRenderPlacement, BRenderView, Error as RenderError, RenderBloom, RenderScene};
use wgpu::TextureFormat;

/// Draws `scene` through its view `view_id` as a [`BoxView`] that moves
/// placements to each of `poses` and compares each image with two views
/// built from the scene at that pose: one that can move the same
/// placements and one that moves none. Returns a line a pose that counts
/// the pixels the moved image differs on from each built one and the most
/// 8-bit steps a channel differs by. The first pose lists the placements
/// that move. The moving view starts at it. The check leaves `scene` at
/// the last pose. Errors unless the scene holds the view and each pose's
/// placements.
///
/// # Arguments
///
/// 1. `size`: the side of the square images
/// 2. `keep`: takes the moved and the still image of each pose where they
///    differ, each with a name for it
pub fn move_check(
    gpu: &Gpu,
    scene: &mut RenderScene,
    view_id: U32Id<BRenderView>,
    poses: &[Vec<(U32Id<BRenderPlacement>, TyTransformF64)>],
    size: u32,
    options: &ViewOptions,
    keep: &mut dyn FnMut(String, &[u8]),
) -> Result<String> {
    let moving: Vec<_> = (poses.first().into_iter().flatten())
        .map(|&(placement, _)| placement)
        .collect();

    let glass = BoxView::draws_glass(&gpu.device);

    // A view of `scene` that can move `movers`, and what moves each.
    let built = |scene: &RenderScene, movers: &[U32Id<BRenderPlacement>]| {
        let mut tiles = TileScene::of(scene, glass, options.detail > 0.0)?;

        let movers: Vec<_> = (movers.iter())
            .map(|&placement| {
                (tiles.mover(placement)).ok_or(Error::Render(RenderError::UnknownPlacement {
                    placement_id: placement,
                }))
            })
            .collect::<Result<_>>()?;

        let view = BoxView::new(
            gpu,
            &tiles,
            RenderBloom::default(),
            TextureFormat::Rgba8UnormSrgb,
            [size, size],
            options,
        )?;

        Ok::<_, Error>((view, movers))
    };

    let image = |view: &mut BoxView, scene: &RenderScene| {
        view_image(gpu, view, scene, [view_id; 2]).map(|[left, _]| left)
    };

    let mut report = String::new();

    for &(placement, transform) in poses.first().into_iter().flatten() {
        scene
            .set_placement_transform(placement, transform)
            .map_err(Error::Render)?;
    }

    let (mut moved, movers) = built(scene, &moving)?;

    for (at, pose) in poses.iter().enumerate() {
        for (&mover, &(placement, transform)) in movers.iter().zip(pose) {
            scene
                .set_placement_transform(placement, transform)
                .map_err(Error::Render)?;

            moved.move_to(mover, transform);
        }

        let (mut fresh, _) = built(scene, &moving)?;
        let (mut still, _) = built(scene, &[])?;

        let moved_image = image(&mut moved, scene)?;
        let still_image = image(&mut still, scene)?;
        let [fresh_off, fresh_most] = differ(&moved_image, &image(&mut fresh, scene)?);
        let [still_off, still_most] = differ(&moved_image, &still_image);

        if still_off > 0 {
            keep(format!("{at}-moved"), &moved_image);
            keep(format!("{at}-still"), &still_image);
        }

        report += &format!(
            "pose {at}: off from a built mover on {fresh_off} pixels by at most {fresh_most}, \
             from a built still view on {still_off} by at most {still_most}\n"
        );
    }

    Ok(report)
}

/// The pixels `a` and `b`, two images of four bytes a pixel, differ on, and
/// the most a channel differs by.
fn differ(a: &[u8], b: &[u8]) -> [u64; 2] {
    let mut off = 0;
    let mut most = 0;

    for (a, b) in a.chunks_exact(4).zip(b.chunks_exact(4)) {
        let step = (a.iter().zip(b))
            .map(|(a, b)| a.abs_diff(*b))
            .max()
            .unwrap_or(0);

        off += u64::from(step > 0);
        most = most.max(u64::from(step));
    }

    [off, most]
}
