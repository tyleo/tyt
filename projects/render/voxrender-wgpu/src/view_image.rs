use crate::{
    BoxView, Error, Gpu, Result, ViewEye, ViewHistory, ViewTarget, eye_texture, map_readback,
    world_to_clip,
};
use branded_id::U32Id;
use voxrender::{BRenderView, Error as RenderError, RenderScene};
use wgpu::{
    BufferAddress, BufferDescriptor, BufferUsages, COPY_BYTES_PER_ROW_ALIGNMENT,
    CommandEncoderDescriptor, Extent3d, Origin3d, TexelCopyBufferInfo, TexelCopyBufferLayout,
    TexelCopyTextureInfo, TextureAspect, TextureUsages, TextureViewDescriptor,
};

/// What `boxes` draws through two of `scene`'s views, one an eye, as each
/// eye's texels in the format and the size the view draws to, row by row.
/// A view that keeps a history draws the frames that settle it first.
/// Errors unless the views are the scene's and the device has multiview.
/// Panics unless a texel of the view's format takes four bytes.
pub fn view_image(
    gpu: &Gpu,
    boxes: &mut BoxView,
    scene: &RenderScene,
    view_ids: [U32Id<BRenderView>; 2],
) -> Result<[Vec<u8>; 2]> {
    let (format, size) = (boxes.format(), boxes.size());
    let [width, height] = size;

    assert_eq!(
        format.block_copy_size(None),
        Some(4),
        "a texel of the view's format takes four bytes"
    );

    let eye = |view_id| {
        let view = scene
            .view(view_id)
            .ok_or(Error::Render(RenderError::UnknownView { view_id }))?;

        Ok(ViewEye {
            world_to_clip: world_to_clip(scene, view, width, height),
            position: view.pose.position,
        })
    };

    let eyes = [eye(view_ids[0])?, eye(view_ids[1])?];

    let texture = |label, format, usage| eye_texture(&gpu.device, label, size, format, usage);

    let color = texture(
        "view eyes",
        format,
        TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
    );
    let depth = texture(
        "view depth",
        BoxView::DEPTH,
        TextureUsages::RENDER_ATTACHMENT,
    );

    let row_bytes = (width * 4).next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);

    let readback = gpu.device.create_buffer(&BufferDescriptor {
        label: Some("view readback"),
        size: BufferAddress::from(row_bytes) * BufferAddress::from(height) * 2,
        usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });

    let target = ViewTarget {
        color: &color.create_view(&TextureViewDescriptor::default()),
        depth: &depth.create_view(&TextureViewDescriptor::default()),
    };

    let frame = |boxes: &mut BoxView| {
        let mut encoder = gpu
            .device
            .create_command_encoder(&CommandEncoderDescriptor {
                label: Some("view"),
            });

        boxes.prepare(gpu.queue.ungated(), &[eyes], 1.0);
        boxes.encode(&mut encoder, &[target], boxes.sky());

        encoder
    };

    if boxes.keeps_history() {
        for _ in 1..ViewHistory::SETTLED {
            gpu.queue.submit([frame(boxes).finish()]);
        }
    }

    let mut encoder = frame(boxes);

    encoder.copy_texture_to_buffer(
        TexelCopyTextureInfo {
            texture: &color,
            mip_level: 0,
            origin: Origin3d::ZERO,
            aspect: TextureAspect::All,
        },
        TexelCopyBufferInfo {
            buffer: &readback,
            layout: TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row_bytes),
                rows_per_image: Some(height),
            },
        },
        Extent3d {
            width,
            height,
            depth_or_array_layers: 2,
        },
    );

    gpu.queue.submit([encoder.finish()]);

    map_readback(&gpu.device, &readback)?;

    let rows = readback.get_mapped_range(..).map_err(Error::MapRange)?;
    let layer_bytes = row_bytes as usize * height as usize;

    let texels = |layer: &[u8]| {
        layer
            .chunks_exact(row_bytes as usize)
            .flat_map(|row| &row[..width as usize * 4])
            .copied()
            .collect()
    };

    Ok([texels(&rows[..layer_bytes]), texels(&rows[layer_bytes..])])
}
