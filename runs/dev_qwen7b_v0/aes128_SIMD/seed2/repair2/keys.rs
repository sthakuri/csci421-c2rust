use crate::aes::{NB, NR, NK};
use std::slice::from_raw_parts_mut;

pub fn add(state: &mut [[u8; NB]; 4], round_key: &[[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] ^= round_key[i][j];
        }
    }
}

pub fn expansion(key: &[u8; 4 * NK], w: &mut [u8; 4 * NB * (NR + 1)]) {
    let mut w_index = 0;
    for i in 0..NK * 4 {
        w[w_index] = key[i];
        w_index += 1;
    }

    while w_index < NR * 4 * NB {
        let temp = w[w_index - 4];
        if w_index % (NK * 4) == 0 {
            let t = g_mult_sse_byte(2, temp);
            t = g_mult_sse_byte(3, temp);
            t = g_mult_sse_byte(1, t);
            t = g_mult_sse_byte(crate::aes::RCON[w_index / (NK * 4)], t);
            w[w_index] = t;
        } else if NK > 6 && w_index % (NK * 4) == 4 {
            let t = g_mult_sse_byte(2, temp);
            t = g_mult_sse_byte(3, temp);
            t = g_mult_sse_byte(1, t);
            w[w_index] = t;
        } else {
            w[w_index] = w[w_index - 4] ^ w[w_index - NK * 4];
        }
        w_index += 1;
    }
}
