use crate::{
    Error, Result,
    operations::sdf_doc::{EntryPaths, OutlineContour, text_outline},
};
use branded_id::{IteratorExt, U32Id};
use sdfcore::{BSdfShape2d, SdfEntryId, SdfMain, SdfShape2d};
use std::collections::HashMap;

/// The contours of each `text` of `main`, laid out in its embedded font. An
/// error starts with where `paths` points for the failing text.
pub fn text_outlines(
    main: &SdfMain,
    paths: &EntryPaths,
) -> Result<HashMap<U32Id<BSdfShape2d>, Vec<OutlineContour>>> {
    let state = main.state();
    let mut outlines = HashMap::new();

    for (shape2d_id, shape) in state.shapes2d.iter().enumerate_ids() {
        let SdfShape2d::Text {
            font_id,
            string,
            size,
            align,
        } = shape
        else {
            continue;
        };

        let at = |message: String| {
            Error::invalid(format!(
                "{}: {message}",
                paths.of(SdfEntryId::Shape2d(shape2d_id))
            ))
        };
        let font = &state.fonts[font_id.to_usize_id()];
        let data = font
            .data()
            .ok_or_else(|| at(format!("the font `{}` must be embedded", font.name())))?;

        let outline = text_outline(data, font.name(), string, *size, *align).map_err(at)?;
        outlines.insert(shape2d_id, outline);
    }

    Ok(outlines)
}
