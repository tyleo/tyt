# voxrender

The render contract for voxel scenes. The contract types describe an image of
a scene. Every renderer draws them through the `Render` trait.
`voxrender-cpu` follows them literally and makes the images every other
renderer is tested against. The planned `voxrender-wgpu` draws the same scene
in realtime. The `fixtures` feature adds the scenes the tests and benchmarks
share.

## Entities

A `U32Id` over one brand addresses each kind of entity:

1. Objects: `BVoxObject`, the id of the voxcore object each mirrors
2. Voxels: `BVoxVoxel`, voxcore's id for the cell's position
3. Materials: `BRenderMaterial`
4. Placements: `BRenderPlacement`
5. Lights: `BRenderLight`
6. Views: `BRenderView`

## The scene

A `RenderScene` is a document flattened for drawing. Objects are dense
grids whose cells each hold one material of the scene's table or nothing.
Placements put an object into world meters under a `TyTransformF64`, one
per root-to-object path of the hierarchy. Lights and views sit in world
space. Every mutation checks the cross-references it could break, so a
placement never points at a released object and a voxel never samples a
released material. `from_vox_main`
flattens a voxcore document: one material per live voxel by the effective
palette, deduplicated into the table, and one placement per path with the
grid origin and the scene scale folded in. A flipbook places its rest frame.
`from_posed_vox_main` flattens the document posed by a `VoxClipPose` from
voxcore's `sample_clip`, whose node fields, flipbook frames, and material
values stand over the document's. `subject_bounds` gives the world bounds of
the live voxels under a set of placements, which the `fit` rule frames.

```rust
let scene = RenderScene::from_vox_main(&main, &[object_id], 0.1)?;

let placement_ids: Vec<_> = scene.iter_placements().map(|(id, _)| id).collect();
let bounds = scene.subject_bounds(&placement_ids)?;
```

## Materials

A `RenderMaterial` carries the shaded properties in linear light: the base
color with its coverage alpha, metalness, roughness, transmission, the index
of refraction, the emissive color and its strength, and the occlusion
strength. The default is glTF's: opaque white, fully metallic and rough, with
no transmission or emission. The index of refraction sets the dielectric
reflectance.

```rust
let brass = RenderMaterial {
    base_color: TyLinSrgbaF64::new(0.8, 0.6, 0.2, 1.0),
    roughness: 0.4,
    ..RenderMaterial::default()
};
```

## Lights

A `RenderLight` is one of four kinds, each carrying the part of a pose it
reads. A directional light is a rotation and shines down its -Z. A point
light is a position in meters with an inverse-square falloff and an
optional range. A spot light is a position and a rotation: it shines down
its -Z with the point light's falloff, fading across a cone between an
inner and an outer half-angle in radians. A hemisphere light is a sky color
above and a ground color below, mixed by a normal's world +Y. The three
shadowing kinds carry a `RenderShadow`: none, one ray per pixel, one per
face, or one per face corner. `RenderLight::shadow_target` gives the
`ShadowTarget` a light's shadow rays head for: the direction toward a
directional light, or a point or spot light's position. The hemisphere casts
none.

```rust
let sun = RenderLight::Directional {
    rotation: TyQuaternionF64::IDENTITY,
    color: TyLinSrgbF64::new(1.0, 1.0, 1.0),
    strength: 3.0,
    shadow: RenderShadow::PerCorner,
};
```

## Views

A `RenderView` is a `TyPoseF64` looking down its -Z with +Y up, and a
`RenderProjection`. A perspective projection holds the slopes of the
image's four edges from the view's -Z. `RenderProjection::from_fov` makes
one from a vertical field of view in radians and an image's shape. An
orthographic projection holds the world units across the shorter image
axis.

```rust
let view = RenderView {
    pose: TyPoseF64::new(TyVector3F64::new(0.0, 0.0, 10.0), TyQuaternionF64::IDENTITY),
    projection: RenderProjection::from_fov(35f64.to_radians(), 640, 480)?,
};
```

A perspective view belongs to its image's shape, and an image of another
shape stretches it. A headset's eye gives its four edges as they are:

```rust
let projection = RenderProjection::Perspective {
    left: angle_left.tan(),
    right: angle_right.tan(),
    up: angle_up.tan(),
    down: angle_down.tan(),
};
```

## Sky

A `RenderSky` is a pixel-art sky at infinity: a background, which is a
cube's six faces or one equirectangular image, and sprites drawn over it,
each its own image. `SkyFace` names the faces and which way each one's
pixels run, and `SkyTexel::from_direction` picks the face and pixel a
direction looks through. `RenderSky::equirect` takes the equirectangular
image, which `EquirectTexel::from_direction` reads. The sky builds its
background's smaller copies, which rough reflections read. Its
`RenderReflections` decides whether the reflections read the sky or the
hemisphere lights. A `RenderSkySprite` is a square image placed by its own
rotation or by a directional light it follows. `RenderScene::set_sky` checks
those lights, and `RenderBackdrop` gives a view's backdrop, the sky along each
pixel's ray with its sprites.

```rust
let sky = RenderSky::new(128, faces, 1.0, RenderReflections::Sky, vec![sun])?;
scene.set_sky(Some(sky))?;

let backdrop = RenderBackdrop::from_view(&scene, view_id, 1024, 1024)?;
```

## Rays

`RenderViewRays` gives the world ray through each pixel center of a view
over an image. A `RenderGridRay` is a ray quantized into one placement's
grid: a fixed-point origin, an integer direction, and an optional last cell.
`to_grid_rays` lowers a view's rays into a placement's grid as integer steps,
so every renderer derives the same ray for a pixel. `to_scene_grid_rays`
lowers a view's rays into every placement's grid, in placement order.
`RenderGridRay::from_ray` quantizes one world ray. `RenderGridRay::toward`
aims a ray at a point and ends it there.

```rust
let rays = RenderViewRays::new(&view, 1024, 1024);
let grid_rays = rays.to_grid_rays(&placement.transform, object.bounds())?;
let ray = grid_rays.ray(512, 512);
```

## Rendering

A renderer implements `Render`, which draws a view of the scene into a
`RenderImage`. A consumer takes the renderer as a dependency, so its caller
picks the render tech. `voxrender-cpu` is the reference.

```rust
let image = renderer.render(
    &scene,
    view_id,
    RenderOcclusion::Corner,
    RenderBloom::default(),
    1024,
    1024,
)?;
```

## Images

A `RenderImage` holds one `RenderPixel` per pixel, rows top to bottom: the
light that reached it in linear radiance and its transmittance, the share
of what lies behind the scene that passes through per channel. A miss has
no light and full transmittance. An opaque hit has its shade and none.
`RenderOcclusion` picks whether a render shades with the corner occlusion
`voxsurface` computes.

`RenderOutput` holds the 8-bit sRGB image a PNG stores.
`RenderOutput::from_image` takes the larger of one minus the peak
transmittance and the peak of the light, clamped to one, as each pixel's
coverage. It runs the light over that coverage through the Khronos PBR
Neutral curve in `tonemap` and scales it back by the coverage. Under a
background color it adds the background scaled by the transmittance and
writes the pixel in sRGB at full alpha. `RenderOutput::from_image_over` lays
each pixel over its pixel of a `RenderBackdrop` the same way. Without a
background color it solves the pixel to be exact over white for a viewer
that blends sRGB values.

```rust
let output = RenderOutput::from_image(&image, None);

let bytes = output.to_bytes();
```
