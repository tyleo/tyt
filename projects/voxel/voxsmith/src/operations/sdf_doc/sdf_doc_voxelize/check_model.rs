use crate::{
    Result,
    operations::sdf_doc::{
        EntryPaths, SdfShapes, check_document, check_shape_boxes, collect_places,
        resolve_materials, text_outlines,
    },
};
use sdfcore::{SdfMain, SdfShape2d};

/// Runs the checks of [`sample()`](crate::operations::sdf_doc::sample()) that
/// read no voxel size over `main`. The checks that lay out a `text` or read a
/// shape's box run only when every font a `text` reads is embedded.
pub fn check_model(main: &SdfMain) -> Result<()> {
    let state = main.state();
    let places = collect_places(state);
    let paths = EntryPaths::new(state, &places);

    check_document(state, &places, &paths)?;
    resolve_materials(state, &paths)?;

    let reads_embedded_fonts = state.shapes2d.iter().all(|shape| match shape {
        SdfShape2d::Text { font_id, .. } => state.fonts[font_id.to_usize_id()].data().is_some(),
        _ => true,
    });
    if reads_embedded_fonts {
        let shapes = SdfShapes::new(main, text_outlines(main, &paths)?);
        check_shape_boxes(state, &shapes, &paths)?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::operations::sdf_doc::{check_model, single_part_main};
    use branded_id::{IdVec, U32Id};
    use sdfcore::{
        SdfFont, SdfFontData, SdfMain, SdfShape2d, SdfShape3d, SdfState, SdfStep, SdfStepMaterial,
        SdfTextAlign,
    };
    use ty_math::TyVector3F64;

    /// A sphere of `radius` elongated about `center`.
    fn elongated(radius: f64, center: TyVector3F64) -> SdfState {
        single_part_main(
            vec![
                SdfShape3d::Sphere {
                    center: TyVector3F64::ZERO,
                    radius,
                },
                SdfShape3d::Elongate {
                    shape_id: U32Id::from_u32(0),
                    lengths: TyVector3F64::X,
                    center,
                },
            ],
            vec![SdfStep::Add {
                name: "ball".to_owned(),
                shape_id: U32Id::from_u32(1),
                material: SdfStepMaterial::Material(U32Id::from_u32(0)),
            }],
        )
        .into_state()
    }

    /// `state` with a `text` in `font`.
    fn with_text(mut state: SdfState, font: SdfFont) -> SdfMain {
        state.fonts = IdVec::from_vec(vec![font]);
        state.shapes2d = IdVec::from_vec(vec![SdfShape2d::Text {
            font_id: U32Id::from_u32(0),
            string: "H".to_owned(),
            size: 0.1,
            align: SdfTextAlign::Start,
        }]);

        SdfMain::new(state).unwrap()
    }

    fn installed() -> SdfFont {
        SdfFont::Installed {
            name: "sign".to_owned(),
            font: "Futura".to_owned(),
        }
    }

    #[test]
    fn a_failing_argument_or_box_errors_without_a_voxel_size() {
        let error = |state| {
            check_model(&SdfMain::new(state).unwrap())
                .unwrap_err()
                .to_string()
        };

        assert!(check_model(&SdfMain::new(elongated(1.0, TyVector3F64::ZERO)).unwrap()).is_ok());
        assert!(
            error(elongated(-1.0, TyVector3F64::ZERO))
                .ends_with("sphere radius must be above zero, not -1")
        );
        assert!(
            error(elongated(1.0, TyVector3F64::X * 2.0))
                .contains("elongate center must be inside its shape's box")
        );
    }

    #[test]
    fn a_text_in_a_font_that_is_not_embedded_leaves_the_text_and_boxes_unchecked() {
        let off_center = || elongated(1.0, TyVector3F64::X * 2.0);

        assert!(check_model(&with_text(off_center(), installed())).is_ok());

        let embedded = SdfFont::Embedded {
            name: "sign".to_owned(),
            data: SdfFontData::default(),
        };
        let error = check_model(&with_text(elongated(1.0, TyVector3F64::ZERO), embedded))
            .unwrap_err()
            .to_string();
        assert!(
            error.ends_with("the font `sign` must hold a unitsPerEm above zero, not 0"),
            "{error}"
        );

        let error = check_model(&with_text(elongated(-1.0, TyVector3F64::ZERO), installed()))
            .unwrap_err()
            .to_string();
        assert!(
            error.ends_with("sphere radius must be above zero, not -1"),
            "{error}"
        );
    }
}
