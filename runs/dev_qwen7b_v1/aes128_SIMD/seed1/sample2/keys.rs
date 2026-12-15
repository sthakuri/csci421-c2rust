use crate::aes::{NB, NR, NK};
use std::arch::x86_64::__m128i;

/// Adds the round key to the state matrix.
///
/// # Arguments
///
/// * `state` - A mutable reference to the 4x4 state matrix.
/// * `round_key` - A reference to the 4xNB round key.
pub fn add(state: &mut [[u8; NB]; 4], round_key: &[[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] ^= round_key[i][j];
        }
    }
}

/// Expands the key into a series of round keys.
///
/// # Arguments
///
/// * `key` - A reference to the 4*NK input key.
/// * `w` - A mutable reference to the 4*NB*(NR+1) expanded key.
pub fn expansion(key: &[u8; 4 * NK], w: &mut [u8; 4 * NB * (NR + 1)]) {
    let mut t = [0; NB];
    let mut temp = [0; 4];
    let mut temp_bytes = [0; 16];

    for i in 0..4 * NK {
        w[i] = key[i];
    }

    for i in 4 * NK..4 * NB * (NR + 1) {
        t[0] = w[i - 1];
        t[1] = w[i - 4];
        t[2] = w[i - 8];
        t[3] = w[i - 12];

        if i % (4 * NB) == 0 {
            temp[0] = g_mult(t[0], rcon(i / (4 * NB)));
            temp[1] = g_mult(t[1], rcon(i / (4 * NB)));
            temp[2] = g_mult(t[2], rcon(i / (4 * NB)));
            temp[3] = g_mult(t[3], rcon(i / (4 * NB)));

            for j in 0..4 {
                w[i + j] = t[j] ^ temp[j];
            }
        } else if NK > 6 && i % (4 * NB) == 4 {
            for j in 0..4 {
                temp_bytes[j] = sbox()[t[j] as usize];
                temp_bytes[j + 1] = sbox()[t[j + 1] as usize];
                temp_bytes[j + 2] = sbox()[t[j + 2] as usize];
                temp_bytes[j + 3] = sbox()[t[j + 3] as usize];
            }

            t[0] = sbox()[t[0] as usize];
            t[1] = sbox()[t[1] as usize];
            t[2] = sbox()[t[2] as usize];
            t[3] = sbox()[t[3] as usize];

            for j in 0..4 {
                w[i + j] = t[j] ^ temp_bytes[j];
            }
        } else {
            for j in 0..4 {
                w[i + j] = t[j];
            }
        }
    }
}

/// Returns the round constant for the given round number.
///
/// # Arguments
///
/// * `round` - The current round number.
///
/// # Returns
///
/// The round constant as an 8-bit value.
fn rcon(round: usize) -> u8 {
    match round {
        1 => 0x01,
        2 => 0x02,
        3 => 0x04,
        4 => 0x08,
        5 => 0x10,
        6 => 0x20,
        7 => 0x40,
        8 => 0x80,
        9 => 0x1B,
        10 => 0x36,
        _ => 0,
    }
}
