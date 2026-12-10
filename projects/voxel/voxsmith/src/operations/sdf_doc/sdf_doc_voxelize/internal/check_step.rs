use crate::operations::sdf_doc::ArgumentCheck;
use sdfcore::{SdfStep, SdfStepOnto};
use std::{collections::HashSet, result::Result as StdResult};

/// Checks the arguments of the step `step` other than its shapes, material,
/// and pattern.
pub fn check_step(step: &SdfStep) -> StdResult<(), String> {
    match step {
        SdfStep::Add { .. } | SdfStep::Carve { .. } => Ok(()),

        SdfStep::Coat {
            sides,
            depth,
            slope,
            onto,
            ..
        } => {
            let check = ArgumentCheck::new("coat");
            check.count("sides", sides.len(), 1)?;
            check.above_zero("depth", *depth)?;
            check.above_zero("slope", *slope)?;
            check.at_most("slope", *slope, 90.0, "at most 90")?;
            check_onto(&check, onto)
        }

        SdfStep::Paint { onto, .. } => check_onto(&ArgumentCheck::new("paint"), onto),

        SdfStep::Set { points, size, .. } => {
            let check = ArgumentCheck::new("set");
            check.above_zero("size", *size)?;

            let mut seen = HashSet::with_capacity(points.len());

            match points
                .iter()
                .find(|point| !seen.insert(point.to_array().map(f64::to_bits)))
            {
                Some(point) => Err(check.fail(
                    "points",
                    "distinct",
                    format!("[{}, {}, {}] twice", point.x, point.y, point.z),
                )),

                None => Ok(()),
            }
        }
    }
}

/// Errors on an `onto` that lists no step.
fn check_onto(check: &ArgumentCheck, onto: &SdfStepOnto) -> StdResult<(), String> {
    match onto {
        SdfStepOnto::All => Ok(()),
        SdfStepOnto::Steps(step_ids) => check.count("onto", step_ids.len(), 1),
    }
}

#[cfg(test)]
mod tests {
    use crate::operations::sdf_doc::{all_sides, check_step};
    use branded_id::U32Id;
    use sdfcore::{SdfSide, SdfStep, SdfStepMaterial, SdfStepOnto, SdfStepWithin};
    use ty_math::TyVector3F64;

    /// A `coat` toward `sides` that reaches `depth` under `slope`.
    fn coat(sides: Vec<SdfSide>, depth: f64, slope: f64) -> SdfStep {
        SdfStep::Coat {
            name: "skin".to_string(),
            material: SdfStepMaterial::Material(U32Id::from_u32(0)),
            sides,
            depth,
            slope,
            within: SdfStepWithin::Anywhere,
            onto: SdfStepOnto::All,
        }
    }

    #[test]
    fn a_coat_lists_a_side() {
        assert_eq!(
            check_step(&coat(Vec::new(), 1.0, 90.0)),
            Err("coat sides must be a list of at least 1, not a list of 0".to_string())
        );
        assert!(check_step(&coat(vec![SdfSide::PositiveY], 1.0, 90.0)).is_ok());
    }

    #[test]
    fn a_set_lists_each_point_once_at_a_size_a_coat_reaches_past_zero_and_onto_lists_a_step() {
        let set = |points, size| SdfStep::Set {
            name: "studs".to_string(),
            points,
            size,
            material: SdfStepMaterial::Material(U32Id::from_u32(0)),
        };

        assert!(check_step(&set(vec![TyVector3F64::ZERO, TyVector3F64::X], 0.1)).is_ok());
        assert_eq!(
            check_step(&set(
                vec![TyVector3F64::X, TyVector3F64::ZERO, TyVector3F64::X],
                0.1
            )),
            Err("set points must be distinct, not [1, 0, 0] twice".to_string())
        );
        assert_eq!(
            check_step(&set(vec![TyVector3F64::ZERO], 0.0)),
            Err("set size must be above zero, not 0".to_string())
        );

        assert_eq!(
            check_step(&coat(all_sides(), 0.0, 90.0)),
            Err("coat depth must be above zero, not 0".to_string())
        );
        assert!(check_step(&coat(all_sides(), 1.0, 90.0)).is_ok());
        assert_eq!(
            check_step(&coat(all_sides(), 1.0, 0.0)),
            Err("coat slope must be above zero, not 0".to_string())
        );
        assert_eq!(
            check_step(&coat(all_sides(), 1.0, 95.0)),
            Err("coat slope must be at most 90, not 95".to_string())
        );

        let paint = SdfStep::Paint {
            name: "gilt".to_string(),
            shape_id: U32Id::from_u32(0),
            material: SdfStepMaterial::Material(U32Id::from_u32(0)),
            onto: SdfStepOnto::Steps(Vec::new()),
        };
        assert_eq!(
            check_step(&paint),
            Err("paint onto must be a list of at least 1, not a list of 0".to_string())
        );
    }
}
