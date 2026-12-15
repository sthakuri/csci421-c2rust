use crate::aes::{NB, NR, NK};
pub fn add(state: &mut [[u8; NB]; 4], round_key: &[[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] ^= round_key[i][j];
        }
    }
}

pub fn expansion(key: &[u8; 4 * NK], w: &mut [u8; 4 * NB * (NR + 1)]) {
    let mut i = 0;
    while i < 4 * NK {
        w[i] = key[i];
        i += 1;
    }
    while i < 4 * NB * (NR + 1) {
        let temp = if i % (4 * NK) == 0 {
            let mut new_word = [0u8; 4];
            let mut t = i / (4 * NK);
            new_word[0] = g_mult(w[i - 4 * NK + 12], 0x02) ^ g_mult(w[i - 4 * NK + 5], 0x03) ^ g_mult(w[i - 4 * NK], 0x01) ^ Rcon[t];
            new_word[1] = g_mult(w[i - 4 * NK + 13], 0x02) ^ g_mult(w[i - 4 * NK + 6], 0x03) ^ g_mult(w[i - 4 * NK + 1], 0x01);
            new_word[2] = g_mult(w[i - 4 * NK + 14], 0x02) ^ g_mult(w[i - 4 * NK + 7], 0x03) ^ g_mult(w[i - 4 * NK + 2], 0x01);
            new_word[3] = g_mult(w[i - 4 * NK + 15], 0x02) ^ g_mult(w[i - 4 * NK + 8], 0x03) ^ g_mult(w[i - 4 * NK + 3], 0x01);
            new_word
        } else if NK > 6 && i % (4 * NK) == 4 {
            let mut new_word = [0u8; 4];
            new_word[0] = g_mult(w[i - 4 * NK + 3], 0x02) ^ g_mult(w[i - 4 * NK + 0], 0x03) ^ g_mult(w[i - 4 * NK + 1], 0x01) ^ g_mult(w[i - 4 * NK + 2], 0x01);
            new_word[1] = g_mult(w[i - 4 * NK + 7], 0x02) ^ g_mult(w[i - 4 * NK + 4], 0x03) ^ g_mult(w[i - 4 * NK + 5], 0x01) ^ g_mult(w[i - 4 * NK + 6], 0x01);
            new_word[2] = g_mult(w[i - 4 * NK + 11], 0x02) ^ g_mult(w[i - 4 * NK + 8], 0x03) ^ g_mult(w[i - 4 * NK + 9], 0x01) ^ g_mult(w[i - 4 * NK + 10], 0x01);
            new_word[3] = g_mult(w[i - 4 * NK + 15], 0x02) ^ g_mult(w[i - 4 * NK + 12], 0x03) ^ g_mult(w[i - 4 * NK + 13], 0x01) ^ g_mult(w[i - 4 * NK + 14], 0x01);
            new_word
        } else {
            let mut new_word = [0u8; 4];
            new_word[0] = g_mult(w[i - 4 * NK + 3], 0x02) ^ g_mult(w[i - 4 * NK + 0], 0x03) ^ w[i - 4 * NK + 1];
            new_word[1] = g_mult(w[i - 4 * NK + 7], 0x02) ^ g_mult(w[i - 4 * NK + 4], 0x03) ^ w[i - 4 * NK + 5];
            new_word[2] = g_mult(w[i - 4 * NK + 11], 0x02) ^ g_mult(w[i - 4 * NK + 8], 0x03) ^ w[i - 4 * NK + 9];
            new_word[3] = g_mult(w[i - 4 * NK + 15], 0x02) ^ g_mult(w[i - 4 * NK + 12], 0x03) ^ w[i - 4 * NK + 13];
            new_word
        };
        w[i] = new_word[0];
        w[i + 1] = new_word[1];
        w[i + 2] = new_word[2];
        w[i + 3] = new_word[3];
        i += 4;
    }
}
