use crate::{
    Error, Result,
    operations::object::{
        FitOrFixed, NodeFrames, PoseTransform, RenderElement, ViewProjection, look_rotation,
        pose_in_frame,
    },
};
use ty_math::{TyAngleUnit, TyBoundsF64, TyPoseF64, TyTransformF64, TyVector3Ext, TyVector3F64};
use voxrender::{RenderProjection, RenderView, fit_distance, fit_scale};

/// Resolves a view's `transform` and `projection` to world space. Errors if a
/// `subject` frame, an orbit without a center, or a `fit` has no subject, an
/// orbit about a center takes a `fit`, a `node` frame's glob matches no node
/// path or several, a look-at aims at the view's own position, or a field of
/// view lies outside `(0, 180)` degrees.
///
/// # Arguments
/// * `element` - the view, which errors report.
/// * `subject` - the world bounds of the view's subject, or `None` when it
///   has no voxel.
/// * `width`, `height` - the image size in pixels, whose shorter axis a
///   `fit` fills and whose shape sets a perspective view's left and right
///   edges.
pub fn resolve_view(
    element: &RenderElement,
    transform: &PoseTransform,
    projection: &ViewProjection,
    subject: Option<&TyBoundsF64>,
    node_frames: &NodeFrames,
    width: u32,
    height: u32,
) -> Result<RenderView> {
    let subject = || {
        subject
            .ok_or_else(|| Error::render_record(element.clone(), "frames a subject with no voxel"))
    };

    // A fit frames the whole subject and shrinks a close-up about a point.
    let centered = matches!(
        transform,
        PoseTransform::Orbit {
            center: Some(_),
            ..
        }
    );

    let (position, rotation) = match transform {
        PoseTransform::World { position, rotation } => {
            pose_in_frame(&TyTransformF64::IDENTITY, *position, rotation)
        }

        PoseTransform::Subject { position, rotation } => pose_in_frame(
            &TyTransformF64::from_translation(subject()?.center),
            *position,
            rotation,
        ),

        PoseTransform::Orbit {
            azimuth,
            elevation,
            distance,
            center,
        } => {
            let center = match center {
                Some(center) => *center,
                None => subject()?.center,
            };

            let direction = TyVector3F64::from_azimuth_elevation(
                TyAngleUnit::Degrees.to_radians(*azimuth),
                TyAngleUnit::Degrees.to_radians(*elevation),
            );

            let distance = match *distance {
                FitOrFixed::Fixed(distance) => distance,

                FitOrFixed::Fit => {
                    let whole = match *projection {
                        ViewProjection::Perspective { fov } => fit_distance(
                            subject()?,
                            TyAngleUnit::Degrees.to_radians(fov),
                            width,
                            height,
                        ),

                        // Parallel rays frame by scale alone. The camera sits
                        // one scale out, past the sphere.
                        ViewProjection::Orthographic { .. } => fit_scale(subject()?),
                    };

                    if centered {
                        return Err(Error::render_record(
                            element.clone(),
                            format!(
                                "orbits a point at a `fit` distance, and an orbit about a point \
                                 takes its distance in meters, such as {whole:.3} to frame the \
                                 whole subject"
                            ),
                        ));
                    }

                    whole
                }
            };

            (center + direction * distance, look_rotation(-direction))
        }

        PoseTransform::Node {
            path,
            position,
            rotation,
        } => pose_in_frame(&node_frames.frame(element, path)?, *position, rotation),
    };

    let rotation = rotation
        .ok_or_else(|| Error::render_record(element.clone(), "looks at its own position"))?;

    let projection = match *projection {
        ViewProjection::Perspective { fov } => {
            RenderProjection::from_fov(TyAngleUnit::Degrees.to_radians(fov), width, height)?
        }

        ViewProjection::Orthographic {
            scale: FitOrFixed::Fixed(scale),
        } => RenderProjection::Orthographic { scale },

        ViewProjection::Orthographic {
            scale: FitOrFixed::Fit,
        } if centered => {
            return Err(Error::render_record(
                element.clone(),
                "orbits a point under a `fit` scale, and an orbit about a point takes its \
                 scale in meters",
            ));
        }

        ViewProjection::Orthographic {
            scale: FitOrFixed::Fit,
        } => RenderProjection::Orthographic {
            scale: fit_scale(subject()?),
        },
    };

    Ok(RenderView {
        pose: TyPoseF64::new(position, rotation),
        projection,
    })
}

#[cfg(test)]
mod tests {
    use crate::{
        Error, Result,
        operations::object::{
            FitOrFixed, NodeFrames, PoseTransform, RenderElement, Rotation, ViewProjection,
            resolve_view,
        },
    };
    use ty_math::{TyAngleUnit, TyBoundsF64, TyQuaternionExt, TyQuaternionF64, TyVector3F64};
    use voxcore::VoxMain;
    use voxrender::{FIT_MARGIN, RenderProjection, RenderView, fit_scale};

    fn element() -> RenderElement {
        RenderElement::ViewTransform {
            name: "hero".to_owned(),
        }
    }

    fn subject() -> TyBoundsF64 {
        TyBoundsF64::new(TyVector3F64::new(1.0, 2.0, 3.0), TyVector3F64::ONE)
    }

    /// The view `transform` and `projection` resolve to over `subject` in a
    /// 10 by 10 image with no node frames.
    fn resolve(
        transform: PoseTransform,
        projection: ViewProjection,
        subject: Option<&TyBoundsF64>,
    ) -> Result<RenderView> {
        let frames = NodeFrames::new(&VoxMain::<()>::default(), 1.0);
        resolve_view(
            &element(),
            &transform,
            &projection,
            subject,
            &frames,
            10,
            10,
        )
    }

    /// An orbit at `azimuth` and `elevation` degrees about `center`.
    fn orbit(
        azimuth: f64,
        elevation: f64,
        distance: FitOrFixed,
        center: Option<TyVector3F64>,
    ) -> PoseTransform {
        PoseTransform::Orbit {
            azimuth,
            elevation,
            distance,
            center,
        }
    }

    fn perspective(fov: f64) -> ViewProjection {
        ViewProjection::Perspective { fov }
    }

    fn orthographic(scale: FitOrFixed) -> ViewProjection {
        ViewProjection::Orthographic { scale }
    }

    #[test]
    fn a_world_pose_passes_through_and_the_field_of_view_turns_to_radians() {
        let rotation = TyQuaternionF64::from_axis_angle(TyVector3F64::Y, 0.5);
        let view = resolve(
            PoseTransform::World {
                position: TyVector3F64::new(4.0, 5.0, 6.0),
                rotation: Rotation::Quaternion { value: rotation },
            },
            perspective(90.0),
            None,
        )
        .unwrap();

        assert_eq!(view.pose.position, TyVector3F64::new(4.0, 5.0, 6.0));
        assert_eq!(view.pose.rotation, rotation);
        assert_eq!(
            view.projection,
            RenderProjection::from_fov(90f64.to_radians(), 10, 10).unwrap()
        );
    }

    #[test]
    fn an_orbit_fits_the_sphere_and_faces_the_center() {
        let view = resolve(
            orbit(0.0, 0.0, FitOrFixed::Fit, None),
            perspective(90.0),
            Some(&subject()),
        )
        .unwrap();

        let distance = 3f64.sqrt() * (1.0 + FIT_MARGIN) / 45f64.to_radians().sin();
        assert!(
            view.pose
                .position
                .abs_diff_eq(subject().center + TyVector3F64::Z * distance, 1e-9)
        );
        assert!(
            view.pose
                .rotation
                .is_approximately_equal(TyQuaternionF64::IDENTITY, 1e-9)
        );

        // From above, the front of the subject lands at the bottom of the
        // image: the view's up is world -Z.
        let top = resolve(
            orbit(0.0, 90.0, FitOrFixed::Fixed(4.0), None),
            perspective(35.0),
            Some(&subject()),
        )
        .unwrap();
        assert!(
            top.pose
                .position
                .abs_diff_eq(subject().center + TyVector3F64::Y * 4.0, 1e-9)
        );
        assert!((top.pose.rotation * -TyVector3F64::Z).abs_diff_eq(-TyVector3F64::Y, 1e-9));
        assert!((top.pose.rotation * TyVector3F64::Y).abs_diff_eq(-TyVector3F64::Z, 1e-9));
    }

    #[test]
    fn an_orbit_about_a_center_takes_its_distance_and_scale_in_meters() {
        let center = TyVector3F64::new(1.0, 3.0, 3.0);
        let about = |distance, projection| {
            resolve(
                orbit(90.0, 0.0, distance, Some(center)),
                projection,
                Some(&subject()),
            )
        };

        let fixed = about(FitOrFixed::Fixed(2.0), perspective(35.0)).unwrap();
        assert!(
            fixed
                .pose
                .position
                .abs_diff_eq(center + TyVector3F64::X * 2.0, 1e-9)
        );
        assert!((fixed.pose.rotation * -TyVector3F64::Z).abs_diff_eq(-TyVector3F64::X, 1e-9));

        let fit = about(FitOrFixed::Fit, perspective(35.0))
            .unwrap_err()
            .to_string();
        assert!(
            fit.contains("takes its distance in meters, such as"),
            "{fit}"
        );

        let scale = about(FitOrFixed::Fixed(2.0), orthographic(FitOrFixed::Fit))
            .unwrap_err()
            .to_string();
        assert!(scale.contains("takes its scale in meters"), "{scale}");
    }

    #[test]
    fn an_orthographic_fit_sets_the_scale_and_seats_the_orbit_one_scale_out() {
        let view = resolve(
            orbit(90.0, 0.0, FitOrFixed::Fit, None),
            orthographic(FitOrFixed::Fit),
            Some(&subject()),
        )
        .unwrap();

        let scale = fit_scale(&subject());
        assert_eq!(view.projection, RenderProjection::Orthographic { scale });
        assert!(
            view.pose
                .position
                .abs_diff_eq(subject().center + TyVector3F64::X * scale, 1e-9)
        );

        let fixed = resolve(
            PoseTransform::World {
                position: TyVector3F64::ZERO,
                rotation: Rotation::Euler {
                    value: TyVector3F64::ZERO,
                    unit: TyAngleUnit::Degrees,
                },
            },
            orthographic(FitOrFixed::Fixed(7.0)),
            None,
        )
        .unwrap();
        assert_eq!(
            fixed.projection,
            RenderProjection::Orthographic { scale: 7.0 }
        );
    }

    #[test]
    fn a_subject_pose_offsets_from_the_center_and_looks_at_it_by_default() {
        let view = resolve(
            PoseTransform::Subject {
                position: TyVector3F64::new(0.0, 0.0, 5.0),
                rotation: Rotation::LookAt { target: None },
            },
            perspective(35.0),
            Some(&subject()),
        )
        .unwrap();

        assert_eq!(view.pose.position, TyVector3F64::new(1.0, 2.0, 8.0));
        assert!(
            view.pose
                .rotation
                .is_approximately_equal(TyQuaternionF64::IDENTITY, 1e-9)
        );
    }

    #[test]
    fn a_missing_subject_and_a_look_at_the_eye_error_on_the_element() {
        let reason = |transform, projection| match resolve(transform, projection, None) {
            Err(Error::RenderRecord { element, reason }) => {
                assert_eq!(element, self::element());
                reason
            }

            other => panic!("{other:?}"),
        };

        assert_eq!(
            reason(orbit(0.0, 0.0, FitOrFixed::Fit, None), perspective(35.0)),
            "frames a subject with no voxel"
        );

        assert_eq!(
            reason(
                PoseTransform::World {
                    position: TyVector3F64::ZERO,
                    rotation: Rotation::LookAt { target: None },
                },
                perspective(35.0)
            ),
            "looks at its own position"
        );

        assert_eq!(
            reason(
                PoseTransform::World {
                    position: TyVector3F64::ZERO,
                    rotation: Rotation::Angles {
                        azimuth: 0.0,
                        elevation: 0.0,
                    },
                },
                orthographic(FitOrFixed::Fit)
            ),
            "frames a subject with no voxel"
        );
    }
}
