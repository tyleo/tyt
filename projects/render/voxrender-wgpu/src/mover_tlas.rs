use crate::{BTilePlacement, tlas_rows};
use branded_id::UsizeId;
use ty_math::{TyMatrix4x4F64, TyTransformF64};
use wgpu::{CommandEncoder, Tlas};

/// A view's TLAS, whose movers' instances follow them. A frame that moves a
/// mover rebuilds the TLAS before its passes trace it.
pub struct MoverTlas {
    tlas: Tlas,

    /// Each mover's placement and its slot among the TLAS's instances, for
    /// each mover whose object has quads.
    slots: Vec<(UsizeId<BTilePlacement>, usize)>,

    /// Whether the last [`update`](Self::update) moved an instance.
    moved: bool,
}

impl MoverTlas {
    /// The movers' instances `slots` of `tlas`, as built.
    pub fn new(tlas: Tlas, slots: Vec<(UsizeId<BTilePlacement>, usize)>) -> Self {
        MoverTlas {
            tlas,
            slots,
            moved: false,
        }
    }

    /// Moves each mover's instance to where `placements` stand it when
    /// `moved` says a mover moved since the last update.
    pub fn update(&mut self, placements: &[(TyTransformF64, TyMatrix4x4F64)], moved: bool) {
        self.moved = moved;

        if !moved {
            return;
        }

        for &(placement, slot) in &self.slots {
            let (transform, _) = &placements[placement.to_usize()];

            (self.tlas[slot].as_mut())
                .expect("the build filled each slot")
                .transform = tlas_rows(transform);
        }
    }

    /// Encodes the TLAS's rebuild where the last update moved an instance.
    pub fn encode(&self, encoder: &mut CommandEncoder) {
        if self.moved {
            encoder.build_acceleration_structures([], [&self.tlas]);
        }
    }
}
