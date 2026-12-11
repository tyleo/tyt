/// Number of binary digits in `n`, with `bit_length(0) == 0`.
pub fn bit_length(n: u32) -> u32 {
    u32::BITS - n.leading_zeros()
}
