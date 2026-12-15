use crate::aes::{NB, NR, NK};
pub fn add(state: &mut [[u8; NB]; 4], round_key: &[[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] ^= round_key[i][j];
        }
    }
}

pub fn expansion(key: &[u8; 4 * NK], w: &mut [u8; 4 * NB * (NR + 1)]) {
    for i in 0..NK * 4 {
        w[i] = key[i];
    }

    let mut i = NK * 4;
    while i < NB * (NR + 1) {
        let temp = [
            w[i - 4],
            w[i - 5],
            w[i - 6],
            w[i - 7]
        ];

        let mut t = 0;
        if i % NK == 0 {
            let temp_word = u32::from_be_bytes([temp[0], temp[1], temp[2], temp[3]]);
            let word = (temp_word.rotate_left(8) ^ (temp_word.rotate_left(16) ^ temp_word.rotate_left(24)) & 0xFFE000FF) ^ 0x6A09E667;
            t = word.to_le_bytes()[0];
        } else if NK > 6 && i % NK == 4 {
            t = g_mult(temp[0], 0x02) ^ g_mult(temp[1], 0x03) ^ g_mult(temp[2], 0x02) ^ g_mult(temp[3], 0x03);
        }

        let mut w_prev = [
            w[i - NK * 4],
            w[i - NK * 4 + 1],
            w[i - NK * 4 + 2],
            w[i - NK * 4 + 3]
        ];

        for j in 0..4 {
            w[i + j] = w_prev[j] ^ t;
        }

        i += 4;
    }
}
