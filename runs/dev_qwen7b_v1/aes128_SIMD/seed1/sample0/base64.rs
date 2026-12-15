use crate::aes::{NB};
use std::arch::x86_64::__m128i;
use std::iter;

const BASE64_TABLE: [&str; 64] = [
    "A", "B", "C", "D", "E", "F", "G", "H",
    "I", "J", "K", "L", "M", "N", "O", "P",
    "Q", "R", "S", "T", "U", "V", "W", "X",
    "Y", "Z", "a", "b", "c", "d", "e", "f",
    "g", "h", "i", "j", "k", "l", "m", "n",
    "o", "p", "q", "r", "s", "t", "u", "v",
    "w", "x", "y", "z", "0", "1", "2", "3",
    "4", "5", "6", "7", "8", "9", "+", "/"
];

fn encode_block(triple: u32) -> [char; 4] {
    [
        BASE64_TABLE[(triple >> 18) as usize],
        BASE64_TABLE[(triple >> 12) as usize],
        BASE64_TABLE[(triple >> 6) as usize],
        BASE64_TABLE[triple as usize]
    ]
}

pub fn base64_encode(input: &[u8], len: usize) -> String {
    let output_len = 4 * ((len + 2) / 3);
    let mut output = iter::repeat('A').take(output_len).collect::<String>();

    let mut i = 0;
    while i < len {
        let octet_a = if i < len { input[i] as u32 } else { 0 };
        let octet_b = if i + 1 < len { input[i + 1] as u32 } else { 0 };
        let octet_c = if i + 2 < len { input[i + 2] as u32 } else { 0 };

        let triple = (octet_a << 16) | (octet_b << 8) | octet_c;
        let encoded_block = encode_block(triple);

        output.push_str(&encoded_block.iter().map(|&c| c).collect::<String>());
        i += 3;
    }

    for k in 0..(3 - (len % 3)) % 3 {
        output.pop();
    }

    output
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set;

    for i in 0..8 {
        if second & 1 == 1 {
            p ^= first;
        }

        hi_bit_set = first & 0x80;
        first <<= 1;

        if hi_bit_set {
            first ^= 0x1b;
        }

        second >>= 1;
    }

    p
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut p = _mm_setzero_si128();

    for i in 0..8 {
        let mask = _mm_cmpeq_epi8(second, _mm_set1_epi8((1 << i) as u8));
        let term = _mm_and_si128(mask, first);
        p = _mm_xor_si128(p, term);

        first = _mm_slli_epi8(first, 1);
        let hi_bit_set = _mm_testc_epi16(_mm_set1_epi16(first), _mm_set1_epi16(0x8000));
        if hi_bit_set {
            first = _mm_xor_si128(first, _mm_set1_epi16(0x1b00));
        }
    }

    p
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [0u8; 4 * NB];

    for c in 0..NB {
        let col = [
            state[0][c],
            state[1][c],
            state[2][c],
            state[3][c]
        ];

        let temp_col = [
            g_mult_sse_byte(col[0], 0x02),
            g_mult_sse_byte(col[1], 0x03),
            col[2],
            col[3]
        ];

        temp_state[c] = temp_col[0];
        temp_state[c + NB] = temp_col[1];
        temp_state[c + 2 * NB] = temp_col[2];
        temp_state[c + 3 * NB] = temp_col[3];
    }

    state.copy_from_slice(&temp_state.chunks(NB).map(|chunk| chunk.try_into().unwrap()).collect::<Vec<[u8; NB]>>());
}
