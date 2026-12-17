use crate::fixtures::{
    BenchMotion, CubePath, art_room_scene, cell_noise, painted_object, retain_matte,
    retain_next_object,
};
use std::f64::consts::TAU;
use ty_math::{TyLinSrgbaF64, TyVector3F64, TyVector3U32};
use voxrender::{RenderMaterial, RenderPlacement, RenderScene, fixtures::matte};

/// The seed of the cubes' sizes, colors, loops, and turns.
const SEED: u64 = 6;

/// The cubes' sides in cells, which span a centimeter each.
const SIDES: [u32; 4] = [8, 12, 16, 24];

/// The bench's S6: S1's art room with eight matte cubes that drift on loops
/// and turn through it, with the motion that moves them. The scene holds
/// each cube where its motion starts. The even cubes are solid, and the odd
/// ones keep about half their cells. The first two cubes share a loop's
/// middle, so they pass through each other. The loops reach down through
/// the table's top and what stands on it. With `polished`, the cubes are
/// polished metal of the same colors.
pub fn moving_cubes(polished: bool) -> (RenderScene, BenchMotion) {
    let mut scene = art_room_scene();
    let mut paths = Vec::new();

    // A number in [0, 1) for each of a cube's draws.
    let draw = |cube: u32, what: u32| cell_noise(SEED, TyVector3U32::new(cube, what, 0));

    for cube in 0..8 {
        let side = SIDES[cube as usize % SIDES.len()];

        let colors = [0, 1].map(|shade| {
            let hue = draw(cube, 10 + shade) * TAU;
            let [r, g, b] =
                [0.0, 1.0, 2.0].map(|third| 0.45 + 0.35 * (hue + third * TAU / 3.0).cos());

            if !polished {
                return retain_matte(&mut scene, [r, g, b]);
            }

            scene
                .retain_material(RenderMaterial {
                    metallic: 1.0,
                    roughness: 0.15,
                    ..matte(TyLinSrgbaF64::new(r, g, b, 1.0))
                })
                .expect("a polished color is a valid material")
        });

        let object_id = retain_next_object(
            &mut scene,
            painted_object(&format!("cube {cube}"), TyVector3U32::splat(side), |p| {
                let kept = cube % 2 == 0 || cell_noise(SEED + 8 + u64::from(cube), p) < 0.5;

                kept.then(|| colors[usize::from(cell_noise(SEED + u64::from(cube), p) < 0.5)])
            }),
        );

        // The first cube's loop also serves the second.
        let middle = if cube == 1 { 0 } else { cube };

        let center = TyVector3F64::new(
            1.8 + (draw(middle, 0) - 0.5) * 0.8,
            0.95 + (draw(middle, 1) - 0.5) * 0.3,
            1.45 + (draw(middle, 2) - 0.5) * 0.6,
        );

        let axis = TyVector3F64::new(
            draw(cube, 16) - 0.5,
            draw(cube, 17) - 0.5,
            draw(cube, 18) - 0.5,
        );

        let path = CubePath {
            center,
            swing: TyVector3F64::new(
                0.25 + 0.2 * draw(cube, 3),
                0.1 + 0.15 * draw(cube, 4),
                0.15 + 0.15 * draw(cube, 5),
            ),
            rates: [6, 7, 8].map(|what| TAU / (6.0 + 8.0 * draw(cube, what))),
            phases: [13, 14, 15].map(|what| draw(cube, what) * TAU),
            axis: axis.normalize(),
            spin: TAU / (4.0 + 6.0 * draw(cube, 19)),
            half: TyVector3F64::splat(f64::from(side) * 0.01 / 2.0),
            scale: 0.01,
        };

        let placement = scene
            .retain_placement(RenderPlacement {
                object_id,
                transform: path.at(0.0),
            })
            .expect("a cube's transform is valid");

        paths.push((placement, path));
    }

    (scene, BenchMotion::new(paths))
}

#[cfg(test)]
mod tests {
    use crate::fixtures::moving_cubes;

    #[test]
    fn the_scene_holds_each_cube_where_its_motion_starts() {
        let (scene, motion) = moving_cubes(false);

        for (index, (placement, transform)) in motion.at(0.0).into_iter().enumerate() {
            let placed = scene.placement(placement).unwrap();
            let bounds = scene.object(placed.object_id).unwrap().bounds();

            assert_eq!(placed.transform, transform);

            // The middle of the cube's grid stays at its center as it turns.
            for seconds in [0.0, 2.5, 7.0] {
                let middle = motion.at(seconds)[index]
                    .1
                    .transform_point(bounds.as_dvec3() / 2.0);
                let center = motion.center_at(index, seconds);

                assert!(
                    (middle - center).length() < 1.0e-9,
                    "cube {index} at {seconds} s"
                );
            }
        }
    }
}
