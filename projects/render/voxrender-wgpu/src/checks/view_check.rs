use crate::{BoxView, Error, Gpu, Result, TileScene, ViewOptions, view_image};
use branded_id::U32Id;
use ty_math::{TyLinSrgbF32, TySrgbaU8};
use voxrender::{
    BRenderView, RenderBackdrop, RenderBloom, RenderOcclusion, RenderOutput, RenderScene,
};
use voxrender_cpu::{MapRows, render};
use wgpu::TextureFormat;

/// The 8-bit steps a channel can differ by before its pixel counts as off.
const TOLERANCE: u8 = 8;

/// Maps a render's rows one after another.
struct SerialRows;

impl MapRows for SerialRows {
    fn map_rows<T, F>(&self, height: u32, map_row: F) -> Vec<T>
    where
        T: Send,
        F: Fn(u32) -> T + Sync,
    {
        (0..height).map(map_row).collect()
    }
}

/// Compares the shaded [`BoxView`] of `scene` through two of its views, the
/// left eye's first, with the reference's image of each under `bloom` at
/// `width` by `height`. Returns a line an eye, or one line when both eyes
/// take one view. A line counts the pixels compared, those with a channel
/// off by more than `TOLERANCE`, and the mean difference of a channel. Under
/// a sky, every pixel counts. Without one, only the reference's opaque
/// pixels count. Errors unless the views are the
/// scene's and the device has multiview.
pub fn view_check(
    gpu: &Gpu,
    scene: &RenderScene,
    bloom: RenderBloom,
    view_ids: [U32Id<BRenderView>; 2],
    width: u32,
    height: u32,
    options: &ViewOptions,
) -> Result<String> {
    let glass = BoxView::draws_glass(&gpu.device);
    let tiles = TileScene::of(scene, glass, options.detail > 0.0)?;

    let mut boxes = BoxView::new(
        gpu,
        &tiles,
        bloom,
        TextureFormat::Rgba8UnormSrgb,
        [width, height],
        options,
    )?;

    let texels = view_image(gpu, &mut boxes, scene, view_ids)?;
    let black = TyLinSrgbF32::new(0.0, 0.0, 0.0);

    let eyes: &[(&str, usize)] = if view_ids[0] == view_ids[1] {
        &[("", 0)]
    } else {
        &[("left eye: ", 0), ("right eye: ", 1)]
    };

    let mut report = String::new();

    for &(label, eye) in eyes {
        let image = render(
            &SerialRows,
            scene,
            view_ids[eye],
            RenderOcclusion::Corner,
            bloom,
            width,
            height,
        )
        .map_err(Error::Render)?;

        let backdrop = RenderBackdrop::from_view(scene, view_ids[eye], width, height)
            .map_err(Error::Render)?;

        let reference = match &backdrop {
            Some(backdrop) => {
                RenderOutput::from_image_over(&image, backdrop).map_err(Error::Render)?
            }
            None => RenderOutput::from_image(&image, TySrgbaU8::new(0, 0, 0, u8::MAX)),
        };

        let (mut pixels, mut off, mut sum) = (0u64, 0u64, 0u64);

        for ((pixel, want), got) in image
            .pixels()
            .iter()
            .zip(reference.pixels())
            .zip(texels[eye].chunks_exact(4))
        {
            if backdrop.is_none() && pixel.transmittance != black {
                continue;
            }

            let differences = [want.red, want.green, want.blue]
                .into_iter()
                .zip(got)
                .map(|(want, &got)| want.abs_diff(got));

            pixels += 1;
            off += u64::from(differences.clone().any(|difference| difference > TOLERANCE));
            sum += differences.map(u64::from).sum::<u64>();
        }

        let compared = if backdrop.is_some() {
            "pixels"
        } else {
            "opaque pixels"
        };

        report += &format!(
            "{label}{pixels} {compared}, {off} off by over {TOLERANCE} ({:.3}%), mean difference {:.3} of 255\n",
            off as f64 / pixels.max(1) as f64 * 100.0,
            sum as f64 / (pixels.max(1) * 3) as f64
        );
    }

    Ok(report)
}
