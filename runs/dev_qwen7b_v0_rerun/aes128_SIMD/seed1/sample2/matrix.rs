use crate::aes::{NB, NR};

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];

    for c in 0..NB {
        let col = [state[0][c], state[1][c], state[2][c], state[3][c]];
        let mul_2 = g_mult(col[0], 0x02) ^ g_mult(col[1], 0x03) ^ col[2] ^ col[3];
        let mul_3 = g_mult(col[0], 0x03) ^ g_mult(col[1], 0x02) ^ col[2] ^ col[3];
        let mul_3_inv = g_mult(mul_3, 0x09);
        let mul_2_inv = g_mult(mul_2, 0x0D);

        temp_state[0][c] = mul_2_inv ^ mul_3 ^ col[0];
        temp_state[1][c] = mul_3_inv ^ mul_2 ^ col[1];
        temp_state[2][c] = mul_2_inv ^ mul_3_inv ^ col[2];
        temp_state[3][c] = mul_3 ^ mul_2_inv ^ col[3];
    }

    state.clone_from_slice(&temp_state);
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];

    for c in 0..NB {
        let col = [state[0][c], state[1][c], state[2][c], state[3][c]];
        let mul_2_inv = g_mult(col[0], 0x0E) ^ g_mult(col[1], 0x0B) ^ g_mult(col[2], 0x0D) ^ g_mult(col[3], 0x09);
        let mul_3_inv = g_mult(col[0], 0x09) ^ g_mult(col[1], 0x0E) ^ g_mult(col[2], 0x0B) ^ g_mult(col[3], 0x0D);
        let mul_2 = g_mult(col[0], 0x0D) ^ g_mult(col[1], 0x09) ^ g_mult(col[2], 0x0E) ^ g_mult(col[3], 0x0B);
        let mul_3 = g_mult(col[0], 0x0B) ^ g_mult(col[1], 0x0D) ^ g_mult(col[2], 0x09) ^ g_mult(col[3], 0x0E);

        temp_state[0][c] = mul_2_inv ^ mul_3_inv ^ col[0];
        temp_state[1][c] = mul_3_inv ^ mul_2_inv ^ col[1];
        temp_state[2][c] = mul_2_inv ^ mul_3 ^ col[2];
        temp_state[3][c] = mul_3 ^ mul_2_inv ^ col[3];
    }

    state.clone_from_slice(&temp_state);
}
