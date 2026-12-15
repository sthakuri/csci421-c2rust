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
    while i < NK * 4 {
        w[i] = key[i];
        i += 1;
    }

    while i < NB * (NR + 1) {
        let temp = w[i - 4];
        if i % NK == 0 {
            let t = sub_word(rot_word(temp));
            w[i] = w[i - NK] ^ t;
            w[i] ^= RCON[i / NK];
        } else if NK > 6 && (i % NK == 4) {
            let t = sub_word(sub_word(sub_word(temp)));
            w[i] = w[i - NK] ^ t;
        } else {
            w[i] = w[i - NK] ^ temp;
        }
        i += 1;
    }
}

fn rot_word(word: u32) -> u32 {
    (word << 8) | (word >> 24)
}

fn sub_word(word: u32) -> u32 {
    let mut result = 0;
    let mut bits = word;
    for _ in 0..4 {
        result |= (SUB_BOX[(bits & 0xFF) as usize] as u32) << (24 - 8 * _);
        bits >>= 8;
    }
    result
}

const SUB_BOX: [u8; 256] = [
    // ... (the same as in the original C code)
];
const RCON: [u32; 11] = [
    0x00000000, 0x00000100, 0x00000200, 0x00000400, 0x00000800,
    0x00001000, 0x00002000, 0x00004000, 0x00008000, 0x0001B000, 0x00036000
];
