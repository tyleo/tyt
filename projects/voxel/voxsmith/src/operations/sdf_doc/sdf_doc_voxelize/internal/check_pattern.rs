use crate::operations::sdf_doc::ArgumentCheck;
use sdfcore::{SdfBorder, SdfPattern};
use std::result::Result as StdResult;

/// Checks the arguments of the pattern `pattern`.
pub fn check_pattern(pattern: &SdfPattern) -> StdResult<(), String> {
    match pattern {
        SdfPattern::Bands {
            material_ids,
            period,
            warp,
            ..
        } => {
            let check = ArgumentCheck::new("bands");
            check.count("materials", material_ids.len(), 1)?;
            check.above_zero("period", *period)?;
            check.at_least_zero("warp", *warp)
        }

        SdfPattern::Bricks {
            material_ids,
            length,
            height,
            border,
            ..
        } => {
            let check = ArgumentCheck::new("bricks");
            check.count("materials", material_ids.len(), 1)?;
            check.above_zero("length", *length)?;
            check.above_zero("height", *height)?;

            if let SdfBorder::Seam { width, .. } = border {
                // A border as wide as a brick fills the whole pattern.
                check.above_zero("border width", *width)?;
                check.expect(
                    width < height,
                    "border width",
                    &format!("below height {height}"),
                    width,
                )?;
                check.expect(
                    width < length,
                    "border width",
                    &format!("below length {length}"),
                    width,
                )?;
            }

            Ok(())
        }

        SdfPattern::Cells {
            material_ids,
            size,
            border,
            ..
        } => {
            let check = ArgumentCheck::new("cells");
            check.count("materials", material_ids.len(), 1)?;
            check.above_zero("size", *size)?;

            if let SdfBorder::Seam { width, .. } = border {
                check.above_zero("border width", *width)?;
            }

            Ok(())
        }

        SdfPattern::Checker { material_ids, size } => {
            let check = ArgumentCheck::new("checker");
            check.count("materials", material_ids.len(), 1)?;
            check.above_zero("size", *size)
        }

        SdfPattern::Gradient {
            material_ids,
            from,
            to,
            warp,
            ..
        } => {
            let check = ArgumentCheck::new("gradient");
            check.count("materials", material_ids.len(), 1)?;
            check.ends_apart(*from, *to)?;
            check.at_least_zero("warp", *warp)
        }

        SdfPattern::Grain {
            material_ids,
            period,
            warp,
            ..
        } => {
            let check = ArgumentCheck::new("grain");
            check.count("materials", material_ids.len(), 1)?;
            check.above_zero("period", *period)?;
            check.at_least_zero("warp", *warp)
        }

        SdfPattern::Noise {
            material_ids,
            scale,
            ..
        } => {
            let check = ArgumentCheck::new("noise");
            check.count("materials", material_ids.len(), 1)?;
            check.above_zero("scale", *scale)
        }

        SdfPattern::Speckle {
            accent_ids,
            size,
            density,
            ..
        } => {
            let check = ArgumentCheck::new("speckle");
            check.count("accents", accent_ids.len(), 1)?;
            check.above_zero("size", *size)?;
            check.expect(
                (0.0..=1.0).contains(density),
                "density",
                "from 0 to 1",
                density,
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::operations::sdf_doc::check_pattern;
    use branded_id::U32Id;
    use sdfcore::{SdfBorder, SdfPattern};
    use ty_math::TyAxis3;

    #[test]
    fn a_speckle_takes_a_size_above_zero_and_a_density_from_0_to_1() {
        let speckle = |size, density| SdfPattern::Speckle {
            base_id: U32Id::from_u32(0),
            accent_ids: vec![U32Id::from_u32(1)],
            size,
            density,
            seed: 7,
        };

        assert!(check_pattern(&speckle(0.1, 1.0)).is_ok());
        assert_eq!(
            check_pattern(&speckle(0.0, 0.5)),
            Err("speckle size must be above zero, not 0".to_string())
        );
        assert_eq!(
            check_pattern(&speckle(0.1, 1.5)),
            Err("speckle density must be from 0 to 1, not 1.5".to_string())
        );
    }

    #[test]
    fn a_bricks_border_takes_a_width_above_zero_and_below_the_brick() {
        let bricks = |width| SdfPattern::Bricks {
            material_ids: vec![U32Id::from_u32(0)],
            length: 0.2,
            height: 0.06,
            axis: TyAxis3::Y,
            seed: 1,
            border: SdfBorder::Seam {
                material_id: U32Id::from_u32(1),
                width,
            },
        };

        assert!(check_pattern(&bricks(0.01)).is_ok());
        assert_eq!(
            check_pattern(&bricks(0.0)),
            Err("bricks border width must be above zero, not 0".to_string())
        );
        assert_eq!(
            check_pattern(&bricks(0.06)),
            Err("bricks border width must be below height 0.06, not 0.06".to_string())
        );
    }

    #[test]
    fn a_gradient_takes_ends_in_either_order() {
        let gradient = |from, to| SdfPattern::Gradient {
            material_ids: vec![U32Id::from_u32(0)],
            axis: TyAxis3::Y,
            from,
            to,
            warp: 0.0,
            seed: 0,
        };

        assert!(check_pattern(&gradient(1.9, 2.5)).is_ok());
        assert!(check_pattern(&gradient(2.5, 1.9)).is_ok());
        assert_eq!(
            check_pattern(&gradient(2.5, 2.5)),
            Err("gradient to must be other than from 2.5, not 2.5".to_string())
        );
    }

    #[test]
    fn a_cells_border_takes_a_width_above_zero() {
        let cells = |width| SdfPattern::Cells {
            material_ids: vec![U32Id::from_u32(0)],
            size: 0.2,
            seed: 1,
            border: SdfBorder::Seam {
                material_id: U32Id::from_u32(1),
                width,
            },
        };

        assert!(check_pattern(&cells(0.02)).is_ok());
        assert_eq!(
            check_pattern(&cells(0.0)),
            Err("cells border width must be above zero, not 0".to_string())
        );
    }
}
