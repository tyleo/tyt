/// `seed` as the 32-bit two's-complement integer the hash reads.
pub fn noise_seed(seed: i32) -> u32 {
    seed.cast_unsigned()
}
