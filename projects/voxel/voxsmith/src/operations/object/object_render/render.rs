use crate::{
    Error, Result,
    operations::object::{
        BackgroundRecord, LightRecord, NodeFrames, RenderElement, RenderRecord, RenderedView,
        SkyBackgroundRecord, SkyRecord, SkySpritePlacement, check_object_ids, resolve_light_pose,
        resolve_light_position, resolve_light_rotation, resolve_rotation, resolve_view,
    },
    utilities::{node_paths, object_paths, select_objects},
};
use branded_id::{IdVec, IteratorExt, U32Id};
use std::collections::HashSet;
use ty_math::{TyAngleUnit, TyBoundsF64, TyPoseF64, TySrgbU8, TyVector3F64};
use voxcore::{BVoxObject, VoxExt, VoxMain};
use voxrender::{
    BRenderLight, BRenderPlacement, BRenderView, Render, RenderBackdrop, RenderBloom, RenderLight,
    RenderOutput, RenderScene, RenderSky, RenderSkySprite, RenderSkySpritePlacement,
};

/// Renders the objects `object_ids` of `main` under `record` through
/// `dependencies`, one image per view, placed by the hierarchy nodes reaching them. The transforms resolve
/// against the flattened scene in the order subject bounds, view, then
/// lights, so a `camera`-frame light follows each view. Every view resolves
/// before the first image renders. Each image lies over the background's
/// color, or over the view's backdrop under a sky of an image or with
/// sprites. Errors if:
///
/// 1. `object_ids` is empty, lists an object twice, or lists one that is
///    not one of `main`'s
/// 2. an image side is zero, the scene scale is not finite and positive, or a
///    bloom value is out of range
/// 3. the record holds no view
/// 4. the record's sky has an image or a sprite that [`RenderSky`]
///    refuses
/// 5. a sky's sprite is 180 degrees wide or more, looks at the origin, or
///    follows a light that is not one of the run's directional lights, or a
///    sky with sprites has a color that is not opaque
/// 6. a view's `select` matches none of the rendered objects
/// 7. a transform cannot resolve
pub fn render<D: Render, T: VoxExt>(
    dependencies: &D,
    main: &VoxMain<T>,
    object_ids: &[U32Id<BVoxObject>],
    record: &RenderRecord,
) -> Result<IdVec<BRenderView, RenderedView>> {
    check_object_ids(main, object_ids.iter().copied(), "renders")?;

    check_record(record)?;

    let mut scene = RenderScene::from_vox_main(main, object_ids, record.scene_scale)?;

    let node_frames = NodeFrames::new(main, record.scene_scale);

    let mut views = Vec::with_capacity(record.views.len());

    for view_record in record.views.iter() {
        let subject = subject_bounds(
            main,
            &scene,
            object_ids,
            &view_record.name,
            &view_record.select,
        )?;

        let view = resolve_view(
            &RenderElement::ViewTransform {
                name: view_record.name.clone(),
            },
            &view_record.transform,
            &view_record.projection,
            subject.as_ref(),
            &node_frames,
            record.width,
            record.height,
        )?;

        let view_id = scene.retain_view(view)?;

        let lights = record
            .lights
            .iter()
            .enumerate_ids()
            .map(|(light_id, light)| {
                resolve_light(light_id, light, subject.as_ref(), &node_frames, &view.pose)
            })
            .collect::<Result<Vec<_>>>()?;

        views.push((view_id, view, lights));
    }

    // The lights keep their scene ids from view to view, each posed for the
    // view that renders, so a sprite follows the same light in every view.
    let (_, _, first_lights) = views.first().expect("the record holds a view");

    let light_ids: IdVec<BRenderLight, U32Id<BRenderLight>> = first_lights
        .iter()
        .map(|&light| Ok(scene.retain_light(light)?))
        .collect::<Result<Vec<_>>>()?
        .into();

    if let BackgroundRecord::Sky(sky) = &record.background {
        scene.set_sky(Some(render_sky(sky, &light_ids)?))?;
    }

    let mut outputs = IdVec::with_capacity(views.len());

    for (view_id, view, lights) in views {
        for (&light_id, light) in light_ids.iter().zip(lights) {
            scene.set_light(light_id, light)?;
        }

        let image = dependencies.render(
            &scene,
            view_id,
            record.occlusion,
            record.bloom,
            record.width,
            record.height,
        )?;

        let image = match record.background.color() {
            Some(color) => RenderOutput::from_image(&image, color),

            None => {
                let backdrop =
                    RenderBackdrop::from_view(&scene, view_id, record.width, record.height)?
                        .expect("a background of no one color is a sky");

                RenderOutput::from_image_over(&image, &backdrop)?
            }
        };

        outputs.push(RenderedView { view, image });
    }

    Ok(outputs)
}

/// The scene's form of `sky`, whose sprites follow the run's lights by
/// their scene ids in `light_ids`. Errors if a sprite's look-at aims at the
/// origin, or if [`RenderSky::new`] refuses a face or a sprite.
fn render_sky(
    sky: &SkyRecord,
    light_ids: &IdVec<BRenderLight, U32Id<BRenderLight>>,
) -> Result<RenderSky> {
    let sprites = (sky.sprites.iter().enumerate())
        .map(|(index, sprite)| {
            let placement = match sprite.placement {
                SkySpritePlacement::Rotation { rotation } => RenderSkySpritePlacement::Rotation {
                    rotation: resolve_rotation(&rotation, TyVector3F64::ZERO).ok_or_else(|| {
                        Error::render_record(
                            RenderElement::SkySprite { index },
                            "looks at the origin, where a sprite's rotation is read from",
                        )
                    })?,
                },

                SkySpritePlacement::Light { light_id } => RenderSkySpritePlacement::Light {
                    light_id: light_ids[light_id.to_usize_id()],
                },
            };

            Ok(RenderSkySprite {
                side: sprite.side,
                pixels: sprite.pixels.clone(),
                width: TyAngleUnit::Degrees.to_radians(sprite.width),
                placement,
            })
        })
        .collect::<Result<Vec<_>>>()?;

    Ok(match &sky.background {
        SkyBackgroundRecord::Cube { face_width, faces } => {
            RenderSky::new(*face_width, faces.clone(), sky.strength, sprites)?
        }

        SkyBackgroundRecord::Equirect { width, pixels } => {
            RenderSky::equirect(*width, pixels.clone(), sky.strength, sprites)?
        }

        SkyBackgroundRecord::Color(color) => RenderSky::color(
            TySrgbU8::new(color.red, color.green, color.blue),
            sky.strength,
            sprites,
        )?,
    })
}

/// Errors unless `record` has an image with two positive sides, a bloom in
/// range, at least one view, and a sky that [`check_sky`] passes.
fn check_record(record: &RenderRecord) -> Result<()> {
    if record.width == 0 || record.height == 0 {
        return Err(Error::render_record(
            RenderElement::Image,
            format!(
                "is {} by {}, and each side must be greater than 0",
                record.width, record.height
            ),
        ));
    }

    check_bloom(&record.bloom)?;

    if record.views.is_empty() {
        return Err(Error::render_record(
            RenderElement::Views,
            "holds no view, and a run needs at least one",
        ));
    }

    if let BackgroundRecord::Sky(sky) = &record.background {
        check_sky(sky, record)?;
    }

    Ok(())
}

/// Errors if a sprite of `sky` is not below 180 degrees wide, follows a
/// light that is not one of `record`'s directional lights, or lies over a
/// color that is not opaque.
fn check_sky(sky: &SkyRecord, record: &RenderRecord) -> Result<()> {
    if let SkyBackgroundRecord::Color(color) = sky.background
        && color.alpha != u8::MAX
        && !sky.sprites.is_empty()
    {
        return Err(Error::render_record(
            RenderElement::SkySprite { index: 0 },
            format!(
                "lies over a color of alpha {}, and only an opaque sky holds sprites",
                color.alpha
            ),
        ));
    }

    for (index, sprite) in sky.sprites.iter().enumerate() {
        let element = || RenderElement::SkySprite { index };

        if !(sprite.width > 0.0 && sprite.width < 180.0) {
            return Err(Error::render_record(
                element(),
                format!(
                    "is {} degrees wide, and a sprite's width must be greater than 0 and below \
                     180",
                    sprite.width
                ),
            ));
        }

        if let SkySpritePlacement::Light { light_id } = sprite.placement {
            match record.lights.get(light_id.to_usize_id()) {
                Some(LightRecord::Directional { .. }) => {}

                Some(_) => {
                    return Err(Error::render_record(
                        element(),
                        format!("follows light {light_id}, which is not directional"),
                    ));
                }

                None => {
                    return Err(Error::render_record(
                        element(),
                        format!(
                            "follows light {light_id}, and the run holds {} lights",
                            record.lights.len()
                        ),
                    ));
                }
            }
        }
    }

    Ok(())
}

/// Errors unless `bloom` has a finite strength and threshold of zero or
/// more and a finite positive radius.
fn check_bloom(bloom: &RenderBloom) -> Result<()> {
    // Errors unless `value` is finite and above 0, or at 0 where `zero_fits`.
    let check = |name: &str, value: f64, zero_fits: bool| {
        let (fits, bound) = if zero_fits {
            (value >= 0.0, "0 or more")
        } else {
            (value > 0.0, "greater than 0")
        };

        if value.is_finite() && fits {
            Ok(())
        } else {
            Err(Error::render_record(
                RenderElement::Bloom,
                format!("has a {name} of {value}, and it must be finite and {bound}"),
            ))
        }
    };

    check("strength", bloom.strength, true)?;
    check("radius", bloom.radius, false)?;
    check("threshold", bloom.threshold, true)
}

/// The world bounds of the subject of view `name`: every placement of the
/// rendered objects, or of those `select` matches when it is not empty.
/// `None` where the subject has no live voxel. Errors if `select` matches
/// none of the rendered objects.
fn subject_bounds<T: VoxExt>(
    main: &VoxMain<T>,
    scene: &RenderScene,
    object_ids: &[U32Id<BVoxObject>],
    name: &str,
    select: &[String],
) -> Result<Option<TyBoundsF64>> {
    let rendered: HashSet<U32Id<BVoxObject>> = object_ids.iter().copied().collect();

    let subject: HashSet<U32Id<BVoxObject>> = if select.is_empty() {
        rendered
    } else {
        let matched: HashSet<_> = select_objects(main, select, &[])?
            .into_iter()
            .filter(|object_id| rendered.contains(object_id))
            .collect();

        if matched.is_empty() {
            let mut paths: Vec<String> = object_paths(main, &node_paths(main))
                .into_iter()
                .filter(|(object_id, _)| rendered.contains(object_id))
                .map(|(_, path)| path)
                .collect();
            paths.sort();
            paths.dedup();

            return Err(Error::render_record(
                RenderElement::ViewSelect {
                    name: name.to_owned(),
                },
                format!(
                    "matches none of the rendered objects, whose paths read {}",
                    paths.join(", ")
                ),
            ));
        }

        matched
    };

    let placement_ids: Vec<U32Id<BRenderPlacement>> = scene
        .iter_placements()
        .filter(|(_, placement)| subject.contains(&placement.object_id))
        .map(|(placement_id, _)| placement_id)
        .collect();

    Ok(scene.subject_bounds(&placement_ids)?)
}

/// The light `light_id` of the run resolved to world space for the view at
/// `view` over `subject`.
fn resolve_light(
    light_id: U32Id<BRenderLight>,
    light: &LightRecord,
    subject: Option<&TyBoundsF64>,
    node_frames: &NodeFrames,
    view: &TyPoseF64,
) -> Result<RenderLight> {
    let element = RenderElement::LightTransform { light_id };

    Ok(match light {
        LightRecord::Directional {
            transform,
            shadow,
            color,
            strength,
        } => RenderLight::Directional {
            rotation: resolve_light_rotation(&element, transform, node_frames, view)?,
            color: *color,
            strength: *strength,
            shadow: *shadow,
        },

        LightRecord::Point {
            transform,
            shadow,
            color,
            strength,
            range,
        } => RenderLight::Point {
            position: resolve_light_position(&element, transform, subject, node_frames, view)?,
            color: *color,
            strength: *strength,
            range: *range,
            shadow: *shadow,
        },

        LightRecord::Spot {
            transform,
            shadow,
            color,
            strength,
            range,
            inner_cone,
            outer_cone,
        } => {
            let pose = resolve_light_pose(&element, transform, subject, node_frames, view)?;

            RenderLight::Spot {
                position: pose.position,
                rotation: pose.rotation,
                color: *color,
                strength: *strength,
                range: *range,
                inner_cone: TyAngleUnit::Degrees.to_radians(*inner_cone),
                outer_cone: TyAngleUnit::Degrees.to_radians(*outer_cone),
                shadow: *shadow,
            }
        }

        LightRecord::Hemisphere {
            sky,
            ground,
            strength,
        } => RenderLight::Hemisphere {
            sky: *sky,
            ground: *ground,
            strength: *strength,
        },
    })
}

#[cfg(test)]
mod tests {
    use crate::{
        Error, Result,
        dependencies::DependenciesImpl,
        operations::object::{
            BackgroundRecord, FitOrFixed, LightRecord, PoseTransform, RenderElement, RenderRecord,
            RenderedView, Rotation, RotationTransform, SkyBackgroundRecord, SkyRecord,
            SkySpritePlacement, SkySpriteRecord, SpotTransform, ViewProjection, ViewRecord, render,
        },
        test_utilities::{HookRecorder, two_material_scene},
    };
    use branded_id::{IdVec, U32Id};
    use std::f64::consts::PI;
    use ty_math::{
        TyLinSrgbF64, TyQuaternionExt, TyQuaternionF64, TySrgbaU8, TyTransformF64, TyVector3F64,
        TyVector3I32, TyVector3U32,
    };
    use voxcore::{BVoxObject, VoxHierarchyNode, VoxHierarchyNodeKind, VoxMain, VoxObject};
    use voxrender::{BRenderView, RenderBloom, RenderOcclusion, RenderOutput, RenderShadow};

    /// A red voxel at `x = 0` beside a blue one at `x = 1`.
    fn bar() -> VoxMain<HookRecorder> {
        two_material_scene(
            TyVector3U32::new(2, 1, 1),
            TyVector3I32::ZERO,
            &[(TyVector3U32::ZERO, 0), (TyVector3U32::X, 1)],
        )
    }

    /// The view `name` on an orbit at `azimuth` degrees, level with the
    /// subject.
    fn orbit(name: &str, azimuth: f64) -> ViewRecord {
        ViewRecord {
            name: name.to_owned(),
            transform: PoseTransform::Orbit {
                azimuth,
                elevation: 0.0,
                distance: FitOrFixed::Fit,
                center: None,
            },
            projection: ViewProjection::Perspective { fov: 35.0 },
            select: Vec::new(),
        }
    }

    /// A shadowless headlight that renders a white base color as white.
    fn headlight() -> LightRecord {
        LightRecord::Directional {
            transform: RotationTransform::Camera {
                rotation: Rotation::Angles {
                    azimuth: 0.0,
                    elevation: 0.0,
                },
            },
            shadow: RenderShadow::None,
            color: TyLinSrgbF64::new(1.0, 1.0, 1.0),
            strength: PI,
        }
    }

    /// An 8 by 8 render of `views` under the headlight.
    fn record(views: Vec<ViewRecord>) -> RenderRecord {
        RenderRecord {
            width: 8,
            height: 8,
            background: BackgroundRecord::Color(TySrgbaU8::new(0, 0, 0, 0)),
            occlusion: RenderOcclusion::Corner,
            scene_scale: 1.0,
            bloom: RenderBloom::default(),
            views: IdVec::from(views),
            lights: IdVec::from(vec![headlight()]),
        }
    }

    /// A sky of 2-pixel faces holding `sprites`: -Z one color, +Z another,
    /// and the rest gray.
    fn sky(sprites: Vec<SkySpriteRecord>) -> SkyRecord {
        let face = |red, green, blue| vec![TySrgbaU8::new(red, green, blue, 255); 4];
        let gray = || face(90, 90, 90);

        SkyRecord {
            background: SkyBackgroundRecord::Cube {
                face_width: 2,
                faces: [
                    gray(),
                    gray(),
                    gray(),
                    gray(),
                    face(40, 50, 60),
                    face(10, 20, 30),
                ],
            },
            strength: 1.0,
            sprites,
        }
    }

    /// A 2-pixel sprite of one color, 170 degrees wide, at `placement`.
    fn wide_sprite(placement: SkySpritePlacement) -> SkySpriteRecord {
        SkySpriteRecord {
            side: 2,
            pixels: vec![TySrgbaU8::new(200, 100, 50, 255); 4],
            width: 170.0,
            placement,
        }
    }

    /// A directional light shining from straight ahead of each view.
    fn facing_light() -> LightRecord {
        LightRecord::Directional {
            transform: RotationTransform::Camera {
                rotation: Rotation::Angles {
                    azimuth: 180.0,
                    elevation: 0.0,
                },
            },
            shadow: RenderShadow::None,
            color: TyLinSrgbF64::new(1.0, 1.0, 1.0),
            strength: 1.0,
        }
    }

    /// `record` rendered over the bar alone.
    fn rendered(record: &RenderRecord) -> Result<IdVec<BRenderView, RenderedView>> {
        render(&DependenciesImpl, &bar(), &[U32Id::from_u32(0)], record)
    }

    /// The output of the view `index` of `outputs`.
    fn output(outputs: &IdVec<BRenderView, RenderedView>, index: u32) -> &RenderedView {
        &outputs[U32Id::<BRenderView>::from_u32(index).to_usize_id()]
    }

    /// The pixel at column `x` of row `y` of `image`.
    fn pixel(image: &RenderOutput, x: u32, y: u32) -> [u8; 4] {
        image.pixels()[(y * image.width() + x) as usize].into()
    }

    /// The leftmost opaque pixel of `image`'s middle row.
    fn leftmost_hit(image: &RenderOutput) -> [u8; 4] {
        (0..image.width())
            .map(|x| pixel(image, x, image.height() / 2))
            .find(|pixel| pixel[3] == 255)
            .expect("the bar crosses the middle row")
    }

    #[test]
    fn each_view_yields_an_image_of_the_record_s_size() {
        let outputs = rendered(&record(vec![orbit("front", 0.0)])).unwrap();

        let [RenderedView { view, image }] = outputs.as_slice() else {
            panic!("one view, one output");
        };

        // The front view sits on +Z looking down -Z, the identity rotation.
        assert!(view.pose.position.z > 1.0);
        assert!(
            view.pose
                .rotation
                .is_approximately_equal(TyQuaternionF64::IDENTITY, 1e-9)
        );

        assert_eq!((image.width(), image.height()), (8, 8));

        // The corners miss the bar and the middle row crosses it, red on the
        // left under the headlight. The palette's metals reflect only their
        // color.
        assert_eq!(pixel(image, 0, 0)[3], 0);
        let [red, green, blue, alpha] = leftmost_hit(image);
        assert_eq!(alpha, 255);
        assert!(red > 100 && green < 20 && blue < 20, "{red} {green} {blue}");
    }

    #[test]
    fn a_camera_light_follows_each_view_and_the_outputs_keep_the_view_order() {
        let outputs = rendered(&record(vec![orbit("front", 0.0), orbit("back", 180.0)])).unwrap();

        assert_eq!(outputs.len(), 2);
        assert!(output(&outputs, 0).view.pose.position.z > 0.0);
        assert!(output(&outputs, 1).view.pose.position.z < 0.0);

        // From the back the blue voxel is on the left, and the headlight
        // turned with the view still lights it.
        let [red, _, blue, _] = leftmost_hit(&output(&outputs, 0).image);
        assert!(red > blue);
        let [red, _, blue, _] = leftmost_hit(&output(&outputs, 1).image);
        assert!(blue > 100 && red < 20, "{red} {blue}");
    }

    #[test]
    fn a_subject_spot_lights_the_bar_inside_its_cone_alone() {
        // The spot sits 3.5 past the bar's front face, which it aims at. The
        // bar's left end is 16 degrees off its axis.
        let spot = |inner_cone, outer_cone| LightRecord::Spot {
            transform: SpotTransform::Subject {
                position: TyVector3F64::new(0.0, 0.0, 4.0),
                rotation: Rotation::LookAt { target: None },
            },
            shadow: RenderShadow::None,
            color: TyLinSrgbF64::new(1.0, 1.0, 1.0),
            strength: PI * 3.5 * 3.5,
            range: None,
            inner_cone,
            outer_cone,
        };

        let lit = |inner_cone, outer_cone| {
            let mut record = record(vec![orbit("front", 0.0)]);
            record.lights = IdVec::from(vec![spot(inner_cone, outer_cone)]);
            rendered(&record)
        };

        let wide = lit(30.0, 60.0).unwrap();
        let [red, green, blue, _] = leftmost_hit(&output(&wide, 0).image);
        assert!(red > 100 && green < 20 && blue < 20, "{red} {green} {blue}");

        let narrow = lit(1.0, 2.0).unwrap();
        assert_eq!(leftmost_hit(&output(&narrow, 0).image), [0, 0, 0, 255]);

        assert!(lit(60.0, 30.0).is_err());
    }

    #[test]
    fn the_background_fills_the_misses() {
        let mut record = record(vec![orbit("front", 0.0)]);
        record.background = BackgroundRecord::Color(TySrgbaU8::new(1, 2, 3, 255));

        let outputs = rendered(&record).unwrap();

        assert_eq!(pixel(&output(&outputs, 0).image, 0, 0), [1, 2, 3, 255]);

        // A sky's clear color leaves the misses clear.
        record.background = BackgroundRecord::Sky(SkyRecord {
            background: SkyBackgroundRecord::Color(TySrgbaU8::new(1, 2, 3, 0)),
            strength: 1.0,
            sprites: Vec::new(),
        });

        let outputs = rendered(&record).unwrap();

        assert_eq!(pixel(&output(&outputs, 0).image, 0, 0), [0, 0, 0, 0]);
    }

    #[test]
    fn a_sky_fills_the_misses_and_a_sprite_follows_its_light_in_each_view() {
        let mut record = record(vec![orbit("front", 0.0), orbit("back", 180.0)]);
        record.background = BackgroundRecord::Sky(sky(Vec::new()));

        // The front view looks down -Z and the back view down +Z.
        let outputs = rendered(&record).unwrap();
        assert_eq!(pixel(&output(&outputs, 0).image, 0, 0), [10, 20, 30, 255]);
        assert_eq!(pixel(&output(&outputs, 1).image, 0, 0), [40, 50, 60, 255]);

        // A sprite following a light in the camera frame sits ahead of every
        // view.
        record.lights.push(facing_light());
        record.background =
            BackgroundRecord::Sky(sky(vec![wide_sprite(SkySpritePlacement::Light {
                light_id: U32Id::from_u32(1),
            })]));

        let outputs = rendered(&record).unwrap();
        assert_eq!(pixel(&output(&outputs, 0).image, 0, 0), [200, 100, 50, 255]);
        assert_eq!(pixel(&output(&outputs, 1).image, 0, 0), [200, 100, 50, 255]);

        // A sprite at a rotation in the document's frame stays put.
        record.background =
            BackgroundRecord::Sky(sky(vec![wide_sprite(SkySpritePlacement::Rotation {
                rotation: Rotation::Angles {
                    azimuth: 180.0,
                    elevation: 0.0,
                },
            })]));

        let outputs = rendered(&record).unwrap();
        assert_eq!(pixel(&output(&outputs, 0).image, 0, 0), [200, 100, 50, 255]);
        assert_eq!(pixel(&output(&outputs, 1).image, 0, 0), [40, 50, 60, 255]);
    }

    #[test]
    fn a_bad_sky_errors_on_its_element() {
        let element = |record: &RenderRecord| match rendered(record) {
            Err(Error::RenderRecord { element, .. }) => element,
            other => panic!("{other:?}"),
        };
        let following = |light: u32| {
            wide_sprite(SkySpritePlacement::Light {
                light_id: U32Id::from_u32(light),
            })
        };
        let under = |sky: SkyRecord| {
            let mut record = record(vec![orbit("front", 0.0)]);
            record.lights.push(LightRecord::Hemisphere {
                sky: TyLinSrgbF64::new(1.0, 1.0, 1.0),
                ground: TyLinSrgbF64::new(1.0, 1.0, 1.0),
                strength: 1.0,
            });
            record.background = BackgroundRecord::Sky(sky);
            record
        };
        let sprite_0 = RenderElement::SkySprite { index: 0 };

        assert_eq!(element(&under(sky(vec![following(1)]))), sprite_0);
        assert_eq!(element(&under(sky(vec![following(2)]))), sprite_0);

        let mut flat = following(0);
        flat.width = 180.0;
        assert_eq!(element(&under(sky(vec![flat]))), sprite_0);

        let inward = wide_sprite(SkySpritePlacement::Rotation {
            rotation: Rotation::LookAt { target: None },
        });
        assert_eq!(element(&under(sky(vec![inward]))), sprite_0);

        let mut short = sky(Vec::new());
        let SkyBackgroundRecord::Cube { faces, .. } = &mut short.background else {
            unreachable!("the test sky is a cube");
        };
        faces[0].pop();
        assert!(matches!(rendered(&under(short)), Err(Error::Render(_))));
    }

    #[test]
    fn a_select_narrows_the_subject_the_orbit_is_about() {
        let mut main = bar();

        let mut far = VoxObject::new("far".to_owned(), TyVector3U32::ONE).unwrap();
        far.set_origin(TyVector3I32::new(10, 0, 0));
        far.retain_voxel(far.voxel_id(TyVector3U32::ZERO).unwrap(), &[])
            .unwrap();
        let far_id = main.retain_object(far).unwrap();

        let object_ids = [U32Id::from_u32(0), far_id];

        let both = render(
            &DependenciesImpl,
            &main,
            &object_ids,
            &record(vec![orbit("front", 0.0)]),
        )
        .unwrap();
        assert!((output(&both, 0).view.pose.position.x - 5.5).abs() < 1e-9);

        let mut narrowed = orbit("front", 0.0);
        narrowed.select = vec!["far".to_owned()];

        let far_alone = render(
            &DependenciesImpl,
            &main,
            &object_ids,
            &record(vec![narrowed]),
        )
        .unwrap();
        assert!((output(&far_alone, 0).view.pose.position.x - 10.5).abs() < 1e-9);
    }

    #[test]
    fn a_select_that_matches_nothing_lists_the_rendered_paths() {
        let mut main = bar();

        let far = VoxObject::new("far".to_owned(), TyVector3U32::ONE).unwrap();
        let far_id = main.retain_object(far).unwrap();

        let mut close = orbit("close", 0.0);
        close.select = vec!["handle".to_owned()];

        let error = render(
            &DependenciesImpl,
            &main,
            &[U32Id::from_u32(0), far_id],
            &record(vec![close]),
        )
        .unwrap_err()
        .to_string();
        assert_eq!(
            error,
            "view close's select matches none of the rendered objects, whose paths read a, far"
        );
    }

    #[test]
    fn a_node_frame_view_rides_the_node_placing_the_bar() {
        let mut main = bar();

        // The node turns its +Z to world +X, doubles, and sits at x = 10.
        let node_id = main
            .retain_hierarchy_node(VoxHierarchyNode {
                name: "player".to_owned(),
                transform: TyTransformF64::new(
                    TyVector3F64::new(10.0, 0.0, 0.0),
                    TyQuaternionF64::from_axis_angle(TyVector3F64::Y, 90f64.to_radians()),
                    TyVector3F64::splat(2.0),
                ),
                kind: VoxHierarchyNodeKind::Node {
                    child_node_ids: Vec::new(),
                    child_object_ids: vec![U32Id::from_u32(0)],
                },
            })
            .unwrap();
        main.push_root_hierarchy_node_id(node_id).unwrap();

        let mut riding = orbit("ride", 0.0);
        riding.transform = PoseTransform::Node {
            path: "player".to_owned(),
            position: TyVector3F64::new(0.0, 0.5, 5.0),
            rotation: Rotation::LookAt {
                target: Some(TyVector3F64::new(0.0, 0.5, 0.0)),
            },
        };

        let outputs = render(
            &DependenciesImpl,
            &main,
            &[U32Id::from_u32(0)],
            &record(vec![riding]),
        )
        .unwrap();
        let RenderedView { view, image } = output(&outputs, 0);

        // The offset doubles and turns with the node: 5 along its +Z lands 10
        // along world +X past its origin. The look back runs down -X.
        assert!(
            view.pose
                .position
                .abs_diff_eq(TyVector3F64::new(20.0, 1.0, 0.0), 1e-9)
        );
        assert!((view.pose.rotation * -TyVector3F64::Z).abs_diff_eq(-TyVector3F64::X, 1e-9));

        // The bar rides the same node, so the view sees its red end.
        let [red, green, blue, alpha] = leftmost_hit(image);
        assert_eq!(alpha, 255);
        assert!(red > 100 && green < 20 && blue < 20, "{red} {green} {blue}");
    }

    #[test]
    fn a_bad_selection_errors() {
        let main = bar();
        let record = record(vec![orbit("front", 0.0)]);

        assert!(render(&DependenciesImpl, &main, &[], &record).is_err());

        let twice = U32Id::<BVoxObject>::from_u32(0);
        assert!(render(&DependenciesImpl, &main, &[twice, twice], &record).is_err());

        assert!(render(&DependenciesImpl, &main, &[U32Id::from_u32(7)], &record).is_err());
    }

    #[test]
    fn a_bad_record_errors_on_its_element() {
        let element = |record: &RenderRecord| match rendered(record) {
            Err(Error::RenderRecord { element, .. }) => element,
            other => panic!("{other:?}"),
        };

        let mut zero = record(vec![orbit("front", 0.0)]);
        zero.height = 0;
        assert_eq!(element(&zero), RenderElement::Image);

        for bloom in [
            RenderBloom {
                strength: -1.0,
                ..RenderBloom::default()
            },
            RenderBloom {
                radius: 0.0,
                ..RenderBloom::default()
            },
            RenderBloom {
                threshold: f64::NAN,
                ..RenderBloom::default()
            },
        ] {
            let mut glowing = record(vec![orbit("front", 0.0)]);
            glowing.bloom = bloom;
            assert_eq!(element(&glowing), RenderElement::Bloom, "{bloom:?}");
        }

        assert_eq!(element(&record(Vec::new())), RenderElement::Views);

        let mut looking_inward = orbit("front", 0.0);
        looking_inward.transform = PoseTransform::World {
            position: TyVector3F64::ZERO,
            rotation: Rotation::LookAt { target: None },
        };
        assert_eq!(
            element(&record(vec![looking_inward])),
            RenderElement::ViewTransform {
                name: "front".to_owned()
            }
        );
    }
}
