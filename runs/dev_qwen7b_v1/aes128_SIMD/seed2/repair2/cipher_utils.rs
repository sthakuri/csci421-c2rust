use crate::aes::{NB, NR};
pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set;
    for i in 0..8 {
        if second & 1 == 1 {
            p ^= first << i;
        }
        hi_bit_set = first & 0x80;
        first <<= 1;
        if hi_bit_set != 0 {
            first ^= 0x1B;
        }
        second >>= 1;
    }
    p
}
