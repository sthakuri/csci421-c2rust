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

    for i in NK * 4..4 * NB * (NR + 1) {
        let t = if i % Nk == 0 {
            let temp = [
                g_mult(w[i - Nk + 0], 0x02),
                g_mult(w[i - Nk + 1], 0x03),
                g_mult(w[i - Nk + 2], 0x01),
                g_mult(w[i - Nk + 3], 0x01)
            ];
            let mut new_word = [
                temp[0] ^ g_mult(temp[1], 0x01),
                temp[1] ^ g_mult(temp[2], 0x02),
                temp[2] ^ g_mult(temp[3], 0x03),
                temp[3] ^ g_mult(temp[0], 0x01)
            ];
            if i % Nk == 4 {
                new_word[0] ^= RCON[i / Nk];
                new_word[1] ^= RCON[i / Nk];
                new_word[2] ^= RCON[i / Nk];
                new_word[3] ^= RCON[i / Nk];
            }
            new_word
        } else {
            let temp = [
                w[i - Nk + 0],
                w[i - Nk + 1],
                w[i - Nk + 2],
                w[i - Nk + 3]
            ];
            let mut new_word = [
                temp[0] ^ temp[1] ^ temp[2] ^ temp[3],
                temp[1] ^ temp[2] ^ temp[3] ^ temp[0],
                temp[2] ^ temp[3] ^ temp[0] ^ temp[1],
                temp[3] ^ temp[0] ^ temp[1] ^ temp[2]
            ];
            if i % Nk == 4 {
                new_word[0] ^= RCON[i / Nk];
                new_word[1] ^= RCON[i / Nk];
                new_word[2] ^= RCON[i / Nk];
                new_word[3] ^= RCON[i / Nk];
            }
            new_word
        };

        w[i] = t[0];
        w[i + 1] = t[1];
        w[i + 2] = t[2];
        w[i + 3] = t[3];
    }
}
