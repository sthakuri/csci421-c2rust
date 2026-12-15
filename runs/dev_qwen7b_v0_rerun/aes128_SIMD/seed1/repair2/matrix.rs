use crate::aes::{NB, NR};

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0; NB]; 4];
    for c in 0..NB {
        temp_state[0][c] = (state[0][c] as u16 * 0x02 ^ state[1][c] as u16 * 0x03 ^ state[2][c] as u16 ^ state[3][c] as u16) as u8;
        temp_state[1][c] = (state[0][c] as u16 ^ state[1][c] as u16 * 0x02 ^ state[2][c] as u16 * 0x03 ^ state[3][c] as u16) as u8;
        temp_state[2][c] = (state[0][c] as u16 ^ state[1][c] as u16 ^ state[2][c] as u16 * 0x02 ^ state[3][c] as u16 * 0x03) as u8;
        temp_state[3][c] = (state[0][c] as u16 * 0x03 ^ state[1][c] as u16 ^ state[2][c] as u16 ^ state[3][c] as u16 * 0x02) as u8;
    }
    state.copy_from_slice(&temp_state);
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0; NB]; 4];
    for c in 0..NB {
        temp_state[0][c] = (state[0][c] as u16 * 0x0E ^ state[1][c] as u16 * 0x0B ^ state[2][c] as u16 * 0x0D ^ state[3][c] as u16 * 0x09) as u8;
        temp_state[1][c] = (state[0][c] as u16 * 0x09 ^ state[1][c] as u16 * 0x0E ^ state[2][c] as u16 * 0x0B ^ state[3][c] as u16 * 0x0D) as u8;
        temp_state[2][c] = (state[0][c] as u16 * 0x0D ^ state[1][c] as u16 * 0x09 ^ state[2][c] as u16 * 0x0E ^ state[3][c] as u16 * 0x0B) as u8;
        temp_state[3][c] = (state[0][c] as u16 * 0x0B ^ state[1][c] as u16 * 0x0D ^ state[2][c] as u16 * 0x09 ^ state[3][c] as u16 * 0x0E) as u8;
    }
    state.copy_from_slice(&temp_state);
}
