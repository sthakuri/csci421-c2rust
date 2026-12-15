use crate::aes::{NB, NR, NK};
use crate::cipher_utils::g_mult;
use crate::base64::BASE64_TABLE;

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

    for i in NK * 4..4 * NB * (NR + 1) {
        let mut temp = [
            g_mult(w[i - NK + 0], 0x02),
            g_mult(w[i - NK + 1], 0x03),
            w[i - NK + 2],
            w[i - NK + 3]
        ];

        if i % NK == 0 {
            temp[0] ^= RCON[i / NK];
            temp[1] ^= RCON[i / NK];
            temp[2] ^= RCON[i / NK];
            temp[3] ^= RCON[i / NK];
        } else if i % NK == 4 {
            temp[0] ^= g_mult(temp[0], 0x1B);
            temp[1] ^= g_mult(temp[1], 0x1B);
            temp[2] ^= g_mult(temp[2], 0x1B);
            temp[3] ^= g_mult(temp[3], 0x1B);
        }

        w[i] = temp[0];
        w[i + 1] = temp[1];
        w[i + 2] = temp[2];
        w[i + 3] = temp[3];
    }
}
