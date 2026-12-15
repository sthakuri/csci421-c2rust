use crate::aes::{NB, NR, NK};
pub fn add(state: &mut [[u8; NB]; 4], round_key: &[[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] ^= round_key[i][j];
        }
    }
}
pub fn expansion(key: &[u8; 4 * NK], w: &mut [u8; 4 * NB * (NR + 1)]) {
    let mut temp = [0u8; 16];
    w[..key.len()].copy_from_slice(key);
    for i in 0..NK {
        w[i * 4 + 4] = w[i * 4];
        w[i * 4 + 5] = w[i * 4 + 1];
        w[i * 4 + 6] = w[i * 4 + 2];
        w[i * 4 + 7] = w[i * 4 + 3];
    }
    let mut i = NK * 4;
    while i < NB * (NR + 1) * 4 {
        temp.copy_from_slice(&w[(i - 4)..(i - 4 + 4)]);
        if i % (NB * 4) == 0 {
            temp[0] = g_mult_sse_byte(temp[0], 0x02) ^ g_mult_sse_byte(temp[1], 0x03) ^ g_mult_sse_byte(temp[2], 0x01) ^ g_mult_sse_byte(temp[3], 0x01);
            temp[1] = g_mult_sse_byte(temp[0], 0x01) ^ g_mult_sse_byte(temp[1], 0x02) ^ g_mult_sse_byte(temp[2], 0x03) ^ g_mult_sse_byte(temp[3], 0x01);
            temp[2] = g_mult_sse_byte(temp[0], 0x01) ^ g_mult_sse_byte(temp[1], 0x01) ^ g_mult_sse_byte(temp[2], 0x02) ^ g_mult_sse_byte(temp[3], 0x03);
            temp[3] = g_mult_sse_byte(temp[0], 0x03) ^ g_mult_sse_byte(temp[1], 0x01) ^ g_mult_sse_byte(temp[2], 0x01) ^ g_mult_sse_byte(temp[3], 0x02);
            temp[0] ^= Rcon[i / (NB * 4)];
        } else if NK > 6 && (i % (NB * 4)) == (4 * NK) {
            temp[0] = g_mult_sse_byte(temp[0], 0x02) ^ g_mult_sse_byte(temp[1], 0x02) ^ g_mult_sse_byte(temp[2], 0x02) ^ g_mult_sse_byte(temp[3], 0x02);
            temp[1] = g_mult_sse_byte(temp[0], 0x02) ^ g_mult_sse_byte(temp[1], 0x02) ^ g_mult_sse_byte(temp[2], 0x02) ^ g_mult_sse_byte(temp[3], 0x02);
            temp[2] = g_mult_sse_byte(temp[0], 0x02) ^ g_mult_sse_byte(temp[1], 0x02) ^ g_mult_sse_byte(temp[2], 0x02) ^ g_mult_sse_byte(temp[3], 0x02);
            temp[3] = g_mult_sse_byte(temp[0], 0x02) ^ g_mult_sse_byte(temp[1], 0x02) ^ g_mult_sse_byte(temp[2], 0x02) ^ g_mult_sse_byte(temp[3], 0x02);
        }
        w[i] = temp[0];
        w[i + 1] = temp[1];
        w[i + 2] = temp[2];
        w[i + 3] = temp[3];
        i += 4;
    }
}
