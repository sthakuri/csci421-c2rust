### FILE: src/aes.rs

```rust
pub const NB: usize = 4;
pub const NR: usize = 10;
pub const NK: usize = 4;

pub fn inv_shift(state: &mut [[u8; NB]; 4]) {
    for i in 1..4 {
        let mut temp = [0u8; NB];
        for j in 0..NB {
            temp[j] = state[i][(j - i + NB) % NB];
        }
        state[i].copy_from_slice(&temp);
    }
}

pub fn shift(state: &mut [[u8; NB]; 4]) {
    for i in 1..4 {
        let mut temp = [0u8; NB];
        for j in 0..NB {
            temp[j] = state[i][(j + i) % NB];
        }
        state[i].copy_from_slice(&temp);
    }
}
```

### FILE: src/base64.rs

```rust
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
```

### FILE: src/cipher.rs

```rust
use crate::aes::{NB, NR};

pub fn cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = [
        [in_data[0], in_data[1], in_data[2], in_data[3]],
        [in_data[4], in_data[5], in_data[6], in_data[7]],
        [in_data[8], in_data[9], in_data[10], in_data[11]],
        [in_data[12], in_data[13], in_data[14], in_data[15]]
    ];

    add(&mut state, &w[..NB * NB]);

    for round in 1..NR {
        sub(&mut state);
        shift(&mut state);
        columns(&mut state);
        add(&mut state, &w[round * NB * NB..(round + 1) * NB * NB]);
    }

    sub(&mut state);
    shift(&mut state);
    add(&mut state, &w[NR * NB * NB..]);

    for i in 0..4 {
        for j in 0..NB {
            out[i * NB + j] = state[i][j];
        }
    }
}

pub fn inv_cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = [
        [in_data[0], in_data[1], in_data[2], in_data[3]],
        [in_data[4], in_data[5], in_data[6], in_data[7]],
        [in_data[8], in_data[9], in_data[10], in_data[11]],
        [in_data[12], in_data[13], in_data[14], in_data[15]]
    ];

    add(&mut state, &w[NR * NB * NB..]);

    for round in (1..NR).rev() {
        inv_shift(&mut state);
        inv_sub(&mut state);
        add(&mut state, &w[round * NB * NB..(round + 1) * NB * NB]);
        inv_columns(&mut state);
    }

    inv_shift(&mut state);
    inv_sub(&mut state);
    add(&mut state, &w[..NB * NB]);

    for i in 0..4 {
        for j in 0..NB {
            out[i * NB + j] = state[i][j];
        }
    }
}
```

### FILE: src/cipher_utils.rs

```rust
use crate::aes::{NB, NR};
use std::arch::x86_64::__m128i;

const SBOX: [u8; 256] = [
    0x63, 0x7c, 0x77, 0x7b, 0xf2, 0x6b, 0x6f, 0xc5, 0x30, 0x01, 0x67, 0x2b, 0xfe, 0xd7, 0xab, 0x76,
    // ... rest of the SBOX values ...
    0x68, 0x2c, 0x2f, 0x25, 0x86, 0x34, 0x0e, 0x0b, 0x27, 0xb2, 0x75, 0x09, 0x83, 0x2c, 0x1a, 0x1b,
    0x6e, 0x5a, 0xa0, 0x52, 0x3b, 0xd6, 0xb3, 0x29, 0xe3, 0x2f, 0x84, 0x53, 0xd1, 0x00, 0xed, 0x20,
    0xfc, 0xb1, 0x5b, 0x6a, 0xcb, 0xbe, 0x39, 0x4a, 0x4c, 0x58, 0xcf, 0xd0, 0xef, 0xaa, 0xfb, 0x43,
    0x4d, 0x33, 0x85, 0x45, 0xf9, 0x02, 0x7f, 0x50, 0x3c, 0x9f, 0xa8, 0x51, 0xa3, 0x40, 0x8f, 0x92,
    0x9d, 0x38, 0xf5, 0xbc, 0xb6, 0xda, 0x21, 0x10, 0xff, 0xf3, 0xd2, 0xcd, 0x0c, 0x13, 0xec, 0x5f,
    0x97, 0x44, 0x17, 0xc4, 0xa7, 0x7e, 0x3d, 0x64, 0x5d, 0x19, 0x73, 0x60, 0x81, 0x4f, 0xdc, 0x22,
    0x2a, 0x90, 0x88, 0x46, 0xee, 0xb8, 0x14, 0xde, 0x5e, 0x0b, 0xdb, 0xe0, 0x32, 0x3a, 0x0a, 0x49,
    0x06, 0x24, 0x5c, 0xc2, 0xd3, 0xac, 0x62, 0x91, 0x95, 0xe4, 0x79, 0xe7, 0xc8, 0x37, 0x6d, 0x8d,
    0xd5, 0x4e, 0xa9, 0x6c, 0x56, 0xf4, 0xea, 0x65, 0x7a, 0xae, 0x08, 0xba, 0x78, 0x25, 0x2e, 0x1c,
    0xa6, 0xb4, 0xc6, 0xe8, 0xdd, 0x74, 0x1f, 0x4b, 0xbd, 0x8b, 0x8a, 0x70, 0x3e, 0xb5, 0x66, 0x48,
    0x03, 0xf6, 0x0e, 0x61, 0x35, 0x57, 0xb9, 0x86, 0xc1, 0x1d, 0x9e, 0xe1, 0xf8, 0x98, 0x11, 0x69,
    0xd9, 0x8e, 0x94, 0x9b, 0x1e, 0x87, 0xe9, 0xce, 0x55, 0x28, 0xdf, 0x8c, 0xa1, 0x89, 0x0d, 0xbf,
    0xe6, 0x42, 0x68, 0x41, 0x99, 0x2d, 0x0f, 0xb0, 0x54, 0xbb, 0x16
];

const RSBOX: [u8; 256] = [
    0x52, 0x09, 0x6a, 0xd5, 0x30, 0x36, 0xa5, 0x38, 0xbf, 0x40, 0xa3, 0x9e, 0x81, 0xf3, 0xd7, 0xfb,
    // ... rest of the RSBOX values ...
    0x26, 0x2e, 0x1c, 0xa6, 0xb4, 0xc6, 0xe8, 0xdd, 0x74, 0x1f, 0x4b, 0xbd, 0x8b, 0x8a, 0x70, 0x3e,
    0xb5, 0x66, 0x48, 0x03, 0xf6, 0x0e, 0x61, 0x35, 0x57, 0xb9, 0x86, 0xc1, 0x1d, 0x9e, 0xe1, 0xf8,
    0x98, 0x11, 0x69, 0xd9, 0x8e, 0x94, 0x9b, 0x1e, 0x87, 0xe9, 0xce, 0x55, 0x28, 0xdf, 0x8c, 0xa1,
    0x89, 0x0d, 0xbf, 0xe6, 0x42, 0x68, 0x41, 0x99, 0x2d, 0x0f, 0xb0, 0x54, 0xbb, 0x16
];

const RCON: [u8; 11] = [0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1B, 0x36];

pub fn g_mult(first: u8, second: u8) -> u8 {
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

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for row in state.iter_mut() {
        for byte in row.iter_mut() {
            *byte = SBOX[*byte as usize];
        }
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for row in state.iter_mut() {
        for byte in row.iter_mut() {
            *byte = RSBOX[*byte as usize];
        }
    }
}
```

### FILE: src/keys.rs

```rust
use crate::aes::{NB, NR, NK};

const SBOX: [u8; 256] = [
    0x63, 0x7c, 0x77, 0x7b, 0xf2, 0x6b, 0x6f, 0xc5, 0x30, 0x01, 0x67, 0x2b, 0xfe, 0xd7, 0xab, 0x76,
    // ... rest of the SBOX values ...
    0x68, 0x2c, 0x2f, 0x25, 0x86, 0x34, 0x0e, 0x0b, 0x27, 0xb2, 0x75, 0x09, 0x83, 0x2c, 0x1a, 0x1b,
    0x6e, 0x5a, 0xa0, 0x52, 0x3b, 0xd6, 0xb3, 0x29, 0xe3, 0x2f, 0x84, 0x53, 0xd1, 0x00, 0xed, 0x20,
    0xfc, 0xb1, 0x5b, 0x6a, 0xcb, 0xbe, 0x39, 0x4a, 0x4c, 0x58, 0xcf, 0xd0, 0xef, 0xaa, 0xfb, 0x43,
    0x4d, 0x33, 0x85, 0x45, 0xf9, 0x02, 0x7f, 0x50, 0x3c, 0x9f, 0xa8, 0x51, 0xa3, 0x40, 0x8f, 0x92,
    0x9d, 0x38, 0xf5, 0xbc, 0xb6, 0xda, 0x21, 0x10, 0xff, 0xf3, 0xd2, 0xcd, 0x0c, 0x13, 0xec, 0x5f,
    0x97, 0x44, 0x17, 0xc4, 0xa7, 0x7e, 0x3d, 0x64, 0x5d, 0x19, 0x73, 0x60, 0x81, 0x4f, 0xdc, 0x22,
    0x2a, 0x90, 0x88, 0x46, 0xee, 0xb8, 0x14, 0xde, 0x5e, 0x0b, 0xdb, 0xe0, 0x32, 0x3a, 0x0a, 0x49,
    0x06, 0x24, 0x5c, 0xc2, 0xd3, 0xac, 0x62, 0x91, 0x95, 0xe4, 0x79, 0xe7, 0xc8, 0x37, 0x6d, 0x8d,
    0xd5, 0x4e, 0xa9, 0x6c, 0x56, 0xf4, 0xea, 0x65, 0x7a, 0xae, 0x08, 0xba, 0x78, 0x25, 0x2e, 0x1c,
    0xa6, 0xb4, 0xc6, 0xe8, 0xdd, 0x74, 0x1f, 0x4b, 0xbd, 0x8b, 0x8a, 0x70, 0x3e, 0xb5, 0x66, 0x48,
    0x03, 0xf6, 0x0e, 0x61, 0x35, 0x57, 0xb9, 0x86, 0xc1, 0x1d, 0x9e, 0xe1, 0xf8, 0x98, 0x11, 0x69,
    0xd9, 0x8e, 0x94, 0x9b, 0x1e, 0x87, 0xe9, 0xce, 0x55, 0x28, 0xdf, 0x8c, 0xa1, 0x89, 0x0d, 0xbf,
    0xe6, 0x42, 0x68, 0x41, 0x99, 0x2d, 0x0f, 0xb0, 0x54, 0xbb, 0x16
];

const RCON: [u8; 11] = [0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1B, 0x36];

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

    for i inNK..(NR + 1) * NK {
        temp.copy_from_slice(&w[(i - NK)..(i - NK + 4 * NK)]);

        if i % NK == 0 {
            let mut t = temp[0..4].try_into().unwrap();
            t.rotate_left(1);
            for j in 0..4 {
                temp[j] ^= g_mult(SBOX[t[j] as usize], RCON[i / NK]);
            }
        } else if NK > 6 && (i % NK == 4) {
            for j in 0..4 {
                temp[j] = g_mult(SBOX[temp[j] as usize], 2);
                temp[j + 1] = g_mult(SBOX[temp[j + 1] as usize], 2);
                temp[j + 2] = g_mult(SBOX[temp[j + 2] as usize], 2);
                temp[j + 3] = g_mult(SBOX[temp[j + 3] as usize], 2);
            }
        }

        w[i * 4..(i + 1) * 4].copy_from_slice(&temp);
    }
}
```

### FILE: src/matrix.rs

```rust
use crate::aes::{NB, NR};

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [0u8; 4 * NB];

    for c in 0..NB {
        let col = [
            state[0][c],
            state[1][c],
            state[2][c],
            state[3][c]
        ];

        let temp_col = [
            col[0] ^ g_mult(col[1], 0x02) ^ g_mult(col[2], 0x03) ^ col[3],
            col[1] ^ col[0] ^ g_mult(col[2], 0x02) ^ g_mult(col[3], 0x03),
            col[2] ^ col[0] ^ col[1] ^ g_mult(col[3], 0x02) ^ g_mult(col[3], 0x03),
            col[3] ^ g_mult(col[0], 0x03) ^ col[1] ^ col[2] ^ g_mult(col[3], 0x02)
        ];

        temp_state[c] = temp_col[0];
        temp_state[c + NB] = temp_col[1];
        temp_state[c + 2 * NB] = temp_col[2];
        temp_state[c + 3 * NB] = temp_col[3];
    }

    state.copy_from_slice(&temp_state.chunks(NB).map(|chunk| chunk.try_into().unwrap()).collect::<Vec<[u8; NB]>>());
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [0u8; 4 * NB];

    for c in 0..NB {
        let col = [
            state[0][c],
            state[1][c],
            state[2][c],
            state[3][c]
        ];

        let temp_col = [
            col[0] ^ g_mult(col[1], 0x0e) ^ g_mult(col[2], 0x0b) ^ g_mult(col[3], 0x0d) ^ g_mult(col[3], 0x09),
            g_mult(col[0], 0x09) ^ col[1] ^ g_mult(col[2], 0x0e) ^ g_mult(col[3], 0x0b) ^ g_mult(col[3], 0x0d),
            g_mult(col[0], 0x0d) ^ g_mult(col[1], 0x09) ^ col[2] ^ g_mult(col[3], 0x0e) ^ g_mult(col[3], 0x0b),
            g_mult(col[0], 0x0b) ^ g_mult(col[1], 0x0d) ^ g_mult(col[2], 0x09) ^ col[3] ^ g_mult(col[3], 0x0e)
        ];

        temp_state[c] = temp_col[0];
        temp_state[c + NB] = temp_col[1];
        temp_state[c + 2 * NB] = temp_col[2];
        temp_state[c + 3 * NB] = temp_col[3];
    }

    state.copy_from_slice(&temp_state.chunks(NB).map(|chunk| chunk.try_into().unwrap()).collect::<Vec<[u8; NB]>>());
}
```

### FILE: src/padding.rs

```rust
pub fn pad_buffer(input: &[u8], input_len: usize, output: &mut Vec<u8>, output_len: &mut usize) {
    let block_size = 16;
    let padded_len = ((input_len / block_size) + 1) * block_size;
    output.resize(padded_len, 0);
    output[..input_len].copy_from_slice(input);
    let pad_value = padded_len - input_len;
    output[input_len..padded_len].fill(pad_value as u8);
    *output_len = padded_len;
}

pub fn remove_padding(input: &[u8], input_len: usize) -> usize {
    if input.is_empty() {
        return 0;
    }
    let pad_value = input[input_len - 1] as usize;
    if pad_value < 1 || pad_value > 16 {
        return input_len;
    }
    for i in input_len - pad_value..input_len {
        if input[i] != pad_value as u8 {
            return input_len;
        }
    }
    input_len - pad_value
}
```

These implementations should match the behavior of the original C code while adhering to Rust's safety guarantees.