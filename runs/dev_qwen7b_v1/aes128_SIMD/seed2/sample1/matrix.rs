use crate::aes::{NB, NR};

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut t0 = state[0].clone();
    let mut t1 = state[1].clone();
    let mut t2 = state[2].clone();
    let mut t3 = state[3].clone();

    for i in 0..4 {
        state[0][i] = g_mult(0x02, t0[i]) ^ g_mult(0x03, t1[i]) ^ t2[i] ^ t3[i];
        state[1][i] = t0[i] ^ g_mult(0x02, t1[i]) ^ g_mult(0x03, t2[i]) ^ t3[i];
        state[2][i] = t0[i] ^ t1[i] ^ g_mult(0x02, t2[i]) ^ g_mult(0x03, t3[i]);
        state[3][i] = g_mult(0x03, t0[i]) ^ t1[i] ^ t2[i] ^ g_mult(0x02, t3[i]);
    }
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut t0 = state[0].clone();
    let mut t1 = state[1].clone();
    let mut t2 = state[2].clone();
    let mut t3 = state[3].clone();

    for i in 0..4 {
        state[0][i] = g_mult(0x0e, t0[i]) ^ g_mult(0x0b, t1[i]) ^ g_mult(0x0d, t2[i]) ^ g_mult(0x09, t3[i]);
        state[1][i] = g_mult(0x09, t0[i]) ^ g_mult(0x0e, t1[i]) ^ g_mult(0x0b, t2[i]) ^ g_mult(0x0d, t3[i]);
        state[2][i] = g_mult(0x0d, t0[i]) ^ g_mult(0x09, t1[i]) ^ g_mult(0x0e, t2[i]) ^ g_mult(0x0b, t3[i]);
        state[3][i] = g_mult(0x0b, t0[i]) ^ g_mult(0x0d, t1[i]) ^ g_mult(0x09, t2[i]) ^ g_mult(0x0e, t3[i]);
    }
}
