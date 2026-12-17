use crate::RenderHit;
use std::{
    collections::HashMap,
    hash::{BuildHasher, RandomState},
    sync::Mutex,
};
use ty_math::TyLinSrgbF64;
use voxrender::{Result, ShadowTarget};

/// The locks the memo spreads its entries across, so threads seldom wait.
const SHARDS: usize = 64;

/// Shadows cast from fixed points on faces, each cast once.
pub struct ShadowMemo {
    state: RandomState,

    shards: Vec<Mutex<HashMap<ShadowKey, TyLinSrgbF64>>>,
}

/// Everything a shadow from a fixed point on a face depends on.
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
struct ShadowKey {
    placement: u32,

    face: [i64; 7],

    across: [i64; 2],

    /// Whether the target is a position, then its coordinates' bits.
    target: (bool, [u64; 3]),
}

impl Default for ShadowMemo {
    fn default() -> Self {
        ShadowMemo {
            state: RandomState::new(),
            shards: (0..SHARDS).map(|_| Mutex::default()).collect(),
        }
    }
}

impl ShadowMemo {
    /// The shadow toward `target` from the fixed point on `hit`'s face
    /// `across` units from its min corner. `cast` casts it when the memo
    /// holds none. Errors are not kept.
    pub fn shadow(
        &self,
        hit: &RenderHit,
        across: [i64; 2],
        target: &ShadowTarget,
        cast: impl FnOnce() -> Result<TyLinSrgbF64>,
    ) -> Result<TyLinSrgbF64> {
        let face = &hit.face;

        let (position, point) = match *target {
            ShadowTarget::Direction(direction) => (false, direction),

            ShadowTarget::Position(position) => (true, position),
        };

        let key = ShadowKey {
            placement: hit.placement_id.to_u32(),
            face: [
                face.d as i64,
                i64::from(face.sign),
                i64::from(face.s),
                face.u0 as i64,
                face.u1 as i64,
                face.v0 as i64,
                face.v1 as i64,
            ],
            across,
            target: (position, point.to_array().map(f64::to_bits)),
        };

        let shard = &self.shards[self.state.hash_one(key) as usize % SHARDS];

        if let Some(&kept) = shard
            .lock()
            .expect("no lookup panics holding the lock")
            .get(&key)
        {
            return Ok(kept);
        }

        let shadow = cast()?;

        shard
            .lock()
            .expect("no lookup panics holding the lock")
            .insert(key, shadow);

        Ok(shadow)
    }
}
