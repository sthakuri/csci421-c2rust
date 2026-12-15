use crate::aes::{NB, NR};

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let temp_state = [
        state[0][0] ^ crate::cipher_utils::g_mult(state[1][0], 0x02) ^ crate::cipher_utils::g_mult(state[2][0], 0x03) ^ state[3][0],
        state[0][1] ^ state[1][1] ^ crate::cipher_utils::g_mult(state[2][1], 0x02) ^ crate::cipher_utils::g_mult(state[3][1], 0x03),
        state[0][2] ^ state[1][2] ^ state[2][2] ^ crate::cipher_utils::g_mult(state[3][2], 0x02) ^ crate::cipher_utils::g_mult(state[3][2], 0x03),
        state[0][3] ^ crate::cipher_utils::g_mult(state[1][3], 0x02) ^ state[2][3] ^ state[3][3] ^ crate::cipher_utils::g_mult(state[3][3], 0x02),
    ];

    for c in 0..NB {
        state[0][c] = temp_state[c];
    }
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let temp_state = [
        state[0][0] ^ crate::cipher_utils::g_mult(state[1][0], 0x0e) ^ crate::cipher_utils::g_mult(state[2][0], 0x0b) ^ crate::cipher_utils::g_mult(state[3][0], 0x0d),
        state[0][1] ^ crate::cipher_utils::g_mult(state[1][1], 0x09) ^ crate::cipher_utils::g_mult(state[2][1], 0x0e) ^ crate::cipher_utils::g_mult(state[3][1], 0x0b),
        state[0][2] ^ crate::cipher_utils::g_mult(state[1][2], 0x0d) ^ crate::cipher_utils::g_mult(state[2][2], 0x09) ^ crate::cipher_utils::g_mult(state[3][2], 0x0e),
        state[0][3] ^ crate::cipher_utils::g_mult(state[1][3], 0x0b) ^ crate::cipher_utils::g_mult(state[2][3], 0x0d) ^ crate::cipher_utils::g_mult(state[3][3], 0x09),
    ];

    for c in 0..NB {
        state[0][c] = temp_state[c];
    }
}
