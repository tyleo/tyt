use crate::RenderHit;
use std::{
    cell::RefCell,
    collections::HashMap,
    hash::{BuildHasherDefault, Hasher},
};
use ty_math::TyLinSrgbF64;
use voxrender::{Result, ShadowTarget};

/// Shadows cast from fixed points on faces, each cast once.
#[derive(Default)]
pub struct ShadowMemo {
    shadows: RefCell<HashMap<ShadowKey, TyLinSrgbF64, BuildHasherDefault<FoldHasher>>>,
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

/// A multiply-and-rotate hash over 8-byte words. On these small keys it costs
/// far less than the standard library's.
#[derive(Default)]
struct FoldHasher(u64);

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

        if let Some(&kept) = self.shadows.borrow().get(&key) {
            return Ok(kept);
        }

        let shadow = cast()?;

        self.shadows.borrow_mut().insert(key, shadow);

        Ok(shadow)
    }
}

impl FoldHasher {
    fn fold(&mut self, word: u64) {
        self.0 = (self.0.rotate_left(5) ^ word).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
}

impl Hasher for FoldHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for chunk in bytes.chunks(8) {
            let mut word = [0; 8];
            word[..chunk.len()].copy_from_slice(chunk);

            self.fold(u64::from_le_bytes(word));
        }
    }

    fn write_u8(&mut self, value: u8) {
        self.fold(u64::from(value));
    }

    fn write_u32(&mut self, value: u32) {
        self.fold(u64::from(value));
    }

    fn write_u64(&mut self, value: u64) {
        self.fold(value);
    }

    fn write_usize(&mut self, value: usize) {
        self.fold(value as u64);
    }
}
