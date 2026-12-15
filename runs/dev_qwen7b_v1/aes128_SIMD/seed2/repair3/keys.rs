use crate::aes::{NB, NR, NK};
use crate::cipher_utils::g_mult;
use crate::base64::g_mult_sse_byte;

pub fn add(state: &mut [[u8; NB]; 4], round_key: &[[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] ^= round_key[i][j];
        }
    }
}

pub fn expansion(key: &[u8; 4 * NK], w: &mut [u8; 4 * NB * (NR + 1)]) {
    let mut temp = [0u8; 16];
    for i in 0..NK * 4 {
        temp.copy_from_slice(&key[i..i + 16]);
        w[i * 4..(i + 1) * 4].copy_from_slice(&temp);
    }

    let mut i = NK;
    while i < NB * (NR + 1) {
        let prev_w = &w[(i - 1) * 4..(i) * 4];
        let rotated = prev_w[0] >> 7 | prev_w[1] << 1 | prev_w[2] << 9 | prev_w[3] << 11;
        let sboxed = [g_mult_sse_byte(rotated, 0x01), g_mult_sse_byte((rotated >> 8) as u8, 0x01),
                       g_mult_sse_byte((rotated >> 16) as u8, 0x01), g_mult_sse_byte((rotated >> 24) as u8, 0x01)];
        let rcon_value = RCON[i / NK];
        let rcon_vec = [rcon_value, rcon_value, rcon_value, rcon_value];
        let w_i = [(sboxed[0] ^ rcon_vec[0]), (sboxed[1] ^ rcon_vec[1]), (sboxed[2] ^ rcon_vec[2]), (sboxed[3] ^ rcon_vec[3])];
        w[i * 4..(i + 1) * 4].copy_from_slice(&w_i);
        i += 1;
    }
}
