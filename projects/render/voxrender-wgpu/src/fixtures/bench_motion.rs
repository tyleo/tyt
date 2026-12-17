use crate::{
    TileMover, TileScene,
    fixtures::{CubePath, moving_cubes, scene_builders},
};
use branded_id::U32Id;
use ty_math::{TyTransformF64, TyVector3F64};
use voxrender::{BRenderPlacement, RenderScene};

/// How a moving bench scene's placements move, as a function of time.
pub struct BenchMotion {
    /// Each moving placement with its path.
    paths: Vec<(U32Id<BRenderPlacement>, CubePath)>,
}

impl BenchMotion {
    /// The motion of the first bench scene whose name starts with `name`,
    /// as [`bench_scene`](crate::fixtures::bench_scene()) finds it, or
    /// `None` for a scene that holds still.
    pub fn of(name: &str) -> Option<Self> {
        let (found, _) =
            (scene_builders().into_iter()).find(|(scene_name, _)| scene_name.starts_with(name))?;

        match found {
            "S6 moving cubes" => Some(moving_cubes(false).1),
            "polished moving cubes" => Some(moving_cubes(true).1),
            _ => None,
        }
    }

    /// The motion of each placement along its path.
    pub(crate) fn new(paths: Vec<(U32Id<BRenderPlacement>, CubePath)>) -> Self {
        BenchMotion { paths }
    }

    /// Each moving placement's transform `seconds` into the motion.
    pub fn at(&self, seconds: f64) -> Vec<(U32Id<BRenderPlacement>, TyTransformF64)> {
        (self.paths.iter())
            .map(|(placement, path)| (*placement, path.at(seconds)))
            .collect()
    }

    /// The center of the `index`th moving placement's object `seconds` into
    /// the motion. Panics unless the motion moves that many.
    pub fn center_at(&self, index: usize, seconds: f64) -> TyVector3F64 {
        let (_, path) = &self.paths[index];

        path.center_at(seconds)
    }

    /// Moves `scene`'s moving placements to where they stand `seconds` into
    /// the motion. Panics unless `scene` is the motion's scene.
    pub fn pose(&self, scene: &mut RenderScene, seconds: f64) {
        for (placement, path) in &self.paths {
            scene
                .set_placement_transform(*placement, path.at(seconds))
                .expect("the scene holds the motion's placements");
        }
    }

    /// Marks the moving placements in `tiles` and returns what moves each.
    /// Panics unless `tiles` took the motion's scene.
    pub fn mark(&self, tiles: &mut TileScene) -> Vec<TileMover> {
        (self.paths.iter())
            .map(|&(placement, _)| {
                (tiles.mover(placement)).expect("the tiles took the motion's scene")
            })
            .collect()
    }

    /// Each of `movers`, as [`mark`](Self::mark) returned them, with the
    /// transform of its placement `seconds` into the motion.
    pub fn moves<'a>(
        &'a self,
        movers: &'a [TileMover],
        seconds: f64,
    ) -> impl Iterator<Item = (TileMover, TyTransformF64)> + 'a {
        (movers.iter().zip(&self.paths)).map(move |(&mover, (_, path))| (mover, path.at(seconds)))
    }
}
