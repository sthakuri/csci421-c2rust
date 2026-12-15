use crate::aes::{NB, NR, NK};

pub fn add(state: &mut [[u8; NB]; 4], round_key: &[[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] ^= round_key[i][j];
        }
    }
}

pub fn expansion(key: &[u8; 4 * NK], w: &mut [u8; 4 * NB * (NR + 1)]) {
    let mut temp = [0; 4];
    let sbox = [0x63, 0x7c, 0x77, 0x7b, 0xf2, 0x6b, 0x6f, 0xc5, 0x30, 0x01, 0x67, 0x2b, 0xfe, 0xd7, 0xab, 0x76];
    let rcon = [0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1b, 0x36];

    for i in 0..NK {
        w[i * NB] = key[i * 4];
        w[i * NB + 1] = key[i * 4 + 1];
        w[i * NB + 2] = key[i * 4 + 2];
        w[i * NB + 3] = key[i * 4 + 3];
    }

    for i in NK..(NR + 1) * NK {
        temp[0] = w[(i - 1) * NB];
        temp[1] = w[(i - 1) * NB + 1];
        temp[2] = w[(i - 1) * NB + 2];
        temp[3] = w[(i - 1) * NB + 3];

        if i % NK == 0 {
            temp[0] = sbox[g_mult(rcon[i / NK], temp[0])] ^ (temp[0] >> 8) ^ (temp[0] >> 16) ^ (temp[0] >> 24);
            temp[1] = sbox[g_mult(rcon[i / NK], temp[1])] ^ (temp[1] >> 8) ^ (temp[1] >> 16) ^ (temp[1] >> 24);
            temp[2] = sbox[g_mult(rcon[i / NK], temp[2])] ^ (temp[2] >> 8) ^ (temp[2] >> 16) ^ (temp[2] >> 24);
            temp[3] = sbox[g_mult(rcon[i / NK], temp[3])] ^ (temp[3] >> 8) ^ (temp[3] >> 16) ^ (temp[3] >> 24);
        } else if NK > 6 && i % NK == 4 {
            temp[0] = sbox[temp[0]] ^ (temp[0] >> 8) ^ (temp[0] >> 16) ^ (temp[0] >> 24);
            temp[1] = sbox[temp[1]] ^ (temp[1] >> 8) ^ (temp[1] >> 16) ^ (temp[1] >> 24);
            temp[2] = sbox[temp[2]] ^ (temp[2] >> 8) ^ (temp[2] >> 16) ^ (temp[2] >> 24);
            temp[3] = sbox[temp[3]] ^ (temp[3] >> 8) ^ (temp[3] >> 16) ^ (temp[3] >> 24);
        }

        for j in 0..NB {
            w[i * NB + j] = temp[j] ^ w[(i - NK) * NB + j];
        }
    }
}
