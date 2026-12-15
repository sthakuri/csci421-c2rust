use crate::aes::{NB, NR, NK};
use std::arch::x86_64::__m128i;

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
        let temp = _mm_loadu_si128((__m128i::from_ptr(&w[i - 4 * NB])));
        let mut temp_arr: [u8; 16] = unsafe { std::mem::transmute_copy(&temp, &[] as &[u8; 16]) };

        if i % (4 * NB) == 0 {
            temp_arr = shuffle_and_sbox(&temp_arr);
            temp_arr[0] ^= RCON[i / (4 * NB)];
        } else if NK > 6 && i % (4 * NB) == 4 {
            temp_arr = shuffle_and_double_sbox(&temp_arr);
        }

        let prev_temp = _mm_loadu_si128((__m128i::from_ptr(&w[i - 4 * NB * (NK + 1)])));
        let sum = _mm_add_epi8(prev_temp, _mm_loadu_si128((__m128i::from_ptr(&temp_arr))));
        _mm_storeu_si128((__m128i::from_mut_ptr(&w[i])), sum);
    }
}

fn shuffle_and_sbox(bytes: &[u8; 16]) -> [u8; 16] {
    let mut shuffled = [0u8; 16];
    shuffled[0] = bytes[15];
    shuffled[1] = bytes[14];
    shuffled[2] = bytes[13];
    shuffled[3] = bytes[12];
    shuffled[4] = bytes[5];
    shuffled[5] = bytes[4];
    shuffled[6] = bytes[3];
    shuffled[7] = bytes[2];
    shuffled[8] = bytes[9];
    shuffled[9] = bytes[8];
    shuffled[10] = bytes[7];
    shuffled[11] = bytes[6];
    shuffled[12] = sbox(bytes[0] as usize);
    shuffled[13] = sbox(bytes[1] as usize);
    shuffled[14] = sbox(bytes[2] as usize);
    shuffled[15] = sbox(bytes[3] as usize);
    shuffled
}

fn shuffle_and_double_sbox(bytes: &[u8; 16]) -> [u8; 16] {
    let mut shuffled = [0u8; 16];
    shuffled[0] = bytes[10];
    shuffled[1] = bytes[11];
    shuffled[2] = bytes[12];
    shuffled[3] = bytes[13];
    shuffled[4] = bytes[14];
    shuffled[5] = bytes[15];
    shuffled[6] = bytes[0];
    shuffled[7] = bytes[1];
    shuffled[8] = bytes[2];
    shuffled[9] = bytes[3];
    shuffled[10] = bytes[4];
    shuffled[11] = bytes[5];
    shuffled[12] = sbox(sbox(bytes[6] as usize) as usize);
    shuffled[13] = sbox(sbox(bytes[7] as usize) as usize);
    shuffled[14] = sbox(sbox(bytes[8] as usize) as usize);
    shuffled[15] = sbox(sbox(bytes[9] as usize) as usize);
    shuffled
}

const RCON: [u8; 11] = [0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1B, 0x36];
