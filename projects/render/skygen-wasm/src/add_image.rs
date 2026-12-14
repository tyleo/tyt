use crate::{IMAGES, INPUT};
use skygen::SkygenImage;

/// Keeps an image for recipes to reference by path. The input holds the path
/// as UTF-8, then `width` by `height` RGBA pixels. Returns `0`, or `1` when
/// the input is too short or the path is not UTF-8.
#[unsafe(no_mangle)]
pub extern "C" fn add_image(path_length: u32, width: u32, height: u32) -> u32 {
    let path_length = path_length as usize;
    let pixel_count = width as usize * height as usize;

    let image = INPUT.with_borrow(|input| {
        if input.len() != path_length + pixel_count * 4 {
            return None;
        }

        let path = String::from_utf8(input[..path_length].to_vec()).ok()?;
        let pixels = (input[path_length..].chunks_exact(4))
            .map(|pixel| [pixel[0], pixel[1], pixel[2], pixel[3]])
            .collect();

        Some((
            path,
            SkygenImage {
                width,
                height,
                pixels,
            },
        ))
    });

    match image {
        Some((path, image)) => {
            IMAGES.with_borrow_mut(|images| images.insert(path, image));
            0
        }

        None => 1,
    }
}
