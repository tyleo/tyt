use crate::fixtures::{
    cell_noise, eye_view, painted_object, place_object, retain_matte, retain_next_object,
};
use ty_math::{
    TyLinSrgbF64, TyLinSrgbaF64, TyQuaternionF64, TyTransformF64, TyVector3F64, TyVector3U32,
};
use voxrender::{RenderLight, RenderMaterial, RenderScene, RenderShadow};

/// The meters a cell of the hall spans.
const HALL_CELL: f64 = 0.05;

/// The meters a cell of a torch spans.
const TORCH_CELL: f64 = 0.025;

/// The cells along the hall's length that the torches and the pillars
/// alternate at.
const BAY: u32 = 40;

/// A closed stone hall of 5 cm voxels, 4 by 2.8 by 12 meters inside, with
/// pillars along its walls, a table and benches down its middle, and a
/// torch on each wall between the pillars. Each torch's point light reaches
/// 3 meters and casts `shadow`. Without `shadow`, the torches shed no light.
/// A dim hemisphere stands in for the light that bounces. The view looks
/// down the hall at eye height.
pub fn torch_hall_scene(shadow: Option<RenderShadow>) -> RenderScene {
    let mut scene = RenderScene::default();

    let stones = [
        retain_matte(&mut scene, [0.42, 0.38, 0.33]),
        retain_matte(&mut scene, [0.36, 0.33, 0.3]),
        retain_matte(&mut scene, [0.47, 0.42, 0.35]),
    ];
    let mortar = retain_matte(&mut scene, [0.2, 0.19, 0.17]);
    let pillar_stone = retain_matte(&mut scene, [0.55, 0.5, 0.43]);
    let planks = [
        retain_matte(&mut scene, [0.3, 0.19, 0.1]),
        retain_matte(&mut scene, [0.26, 0.16, 0.08]),
    ];
    let beam = retain_matte(&mut scene, [0.18, 0.11, 0.06]);

    // Inside, the hall runs from cell 4 to cell 84 across, 4 to 60 up,
    // and 4 to 244 along.
    let hall = retain_next_object(
        &mut scene,
        painted_object("hall", TyVector3U32::new(88, 64, 248), |p| {
            let wall = p.x < 4 || p.x >= 84 || p.z < 4 || p.z >= 244;

            // A pillar stands against each long wall between two bays.
            let bay = (p.z + BAY - 4) % BAY;
            let pillar = (p.x < 10 || p.x >= 78) && !(4..36).contains(&bay) && p.z > 8 && p.z < 236;

            if p.y < 4 {
                // Flagstones half a meter wide.
                let stone = TyVector3U32::new(p.x / 10, 0, p.z / 10);

                return Some(if p.x % 10 == 0 || p.z % 10 == 0 {
                    mortar
                } else {
                    stones[(cell_noise(1, stone) * 3.0) as usize]
                });
            }

            if p.y >= 60 {
                return Some(planks[(p.x / 5 % 2) as usize]);
            }

            if p.y >= 56 && p.z % 20 < 3 {
                return Some(beam);
            }

            if pillar {
                return Some(pillar_stone);
            }

            if !wall {
                return None;
            }

            // Blocks 40 cm long and 20 high, each row's joints offset.
            let row = p.y / 4;
            let along = if p.x < 4 || p.x >= 84 { p.z } else { p.x };
            let block = (along + row * 4) / 8;

            Some(if p.y % 4 == 0 || (along + row * 4) % 8 == 0 {
                mortar
            } else {
                stones[(cell_noise(2, TyVector3U32::new(block, row, p.x / 84)) * 3.0) as usize]
            })
        }),
    );

    let wood = retain_matte(&mut scene, [0.34, 0.21, 0.11]);

    let table = retain_next_object(
        &mut scene,
        painted_object("table", TyVector3U32::new(24, 15, 60), |p| {
            let leg = (p.x < 2 || p.x >= 22) && (p.z < 2 || p.z >= 58);

            (p.y >= 13 || leg).then_some(wood)
        }),
    );

    let bench = retain_next_object(
        &mut scene,
        painted_object("bench", TyVector3U32::new(6, 9, 56), |p| {
            let leg = (p.z < 2 || p.z >= 54) && (1..5).contains(&p.x);

            (p.y >= 8 || leg).then_some(wood)
        }),
    );

    let iron = retain_matte(&mut scene, [0.08, 0.08, 0.09]);
    let handle = retain_matte(&mut scene, [0.25, 0.15, 0.07]);

    let flame = scene
        .retain_material(RenderMaterial {
            base_color: TyLinSrgbaF64::new(0.3, 0.12, 0.03, 1.0),
            metallic: 0.0,
            roughness: 0.9,
            emissive_color: TyLinSrgbF64::new(1.0, 0.5, 0.15),
            emissive_strength: 6.0,
            ..RenderMaterial::default()
        })
        .expect("a flame is a valid material");

    // A torch's grid runs out from its wall along +x: a plate on the wall,
    // an arm, a ring around the handle, and the flame atop it.
    let torch = retain_next_object(
        &mut scene,
        painted_object("torch", TyVector3U32::new(7, 20, 8), |p| {
            let middle = (3..5).contains(&p.z);
            let plate = p.x == 0 && (4..12).contains(&p.y) && (2..6).contains(&p.z);
            let arm = (1..4).contains(&p.x) && (7..9).contains(&p.y) && middle;
            let ring = (3..7).contains(&p.x) && (7..9).contains(&p.y) && (2..6).contains(&p.z);
            let stick = (4..6).contains(&p.x) && p.y < 12 && middle;
            let wide = if p.y < 15 { 2 } else { 1 };
            let fire = p.y >= 12
                && p.y < 19
                && (5 - wide..5 + wide).contains(&p.x)
                && (4 - wide..4 + wide).contains(&p.z);

            if fire {
                Some(flame)
            } else if stick {
                Some(handle)
            } else {
                (plate || arm || ring).then_some(iron)
            }
        }),
    );

    let level = TyQuaternionF64::IDENTITY;

    place_object(&mut scene, hall, TyVector3F64::ZERO, level, HALL_CELL);
    place_object(
        &mut scene,
        table,
        TyVector3F64::new(1.6, 0.2, 4.7),
        level,
        HALL_CELL,
    );

    for x in [1.15, 2.95] {
        place_object(
            &mut scene,
            bench,
            TyVector3F64::new(x, 0.2, 4.8),
            level,
            HALL_CELL,
        );
    }

    // The point over the flame where a torch's light shines from, in the
    // torch's grid. The flame shadows a narrow cone under it.
    let shine = TyVector3F64::new(5.0, 24.0, 4.0) * TORCH_CELL;

    for bay in 0..6 {
        let z = f64::from(bay * BAY + BAY / 2 + 4) * HALL_CELL;

        // The left wall's torch looks along +x, the right wall's along -x.
        let sides = [
            (TyVector3F64::new(0.2, 1.4, z - 0.1), level),
            (
                TyVector3F64::new(4.2, 1.4, z + 0.1),
                TyQuaternionF64::from_rotation_y(180f64.to_radians()),
            ),
        ];

        for (position, rotation) in sides {
            place_object(&mut scene, torch, position, rotation, TORCH_CELL);

            let Some(shadow) = shadow else {
                continue;
            };

            let transform = TyTransformF64::new(position, rotation, TyVector3F64::ONE);

            scene
                .retain_light(RenderLight::Point {
                    position: transform.transform_point(shine),
                    color: TyLinSrgbF64::new(1.0, 0.62, 0.3),
                    strength: 2.5,
                    range: Some(3.0),
                    shadow,
                })
                .expect("a torch is a valid light");
        }
    }

    scene
        .retain_light(RenderLight::Hemisphere {
            sky: TyLinSrgbF64::new(0.025, 0.025, 0.03),
            ground: TyLinSrgbF64::new(0.02, 0.016, 0.012),
            strength: 1.0,
        })
        .expect("a hemisphere is a valid light");

    scene
        .retain_view(eye_view(
            TyVector3F64::new(2.2, 1.6, 11.6),
            TyVector3F64::new(2.2, 1.2, 2.0),
        ))
        .expect("a bench view is valid");

    scene
}
