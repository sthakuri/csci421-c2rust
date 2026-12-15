### FILE: src/aes.rs

```rust
pub const NB: usize = 4;
pub const NR: usize = 10;
pub const NK: usize = 4;

pub fn inv_shift(state: &mut [[u8; NB]; 4]) {
    for i in 1..4 {
        let mut temp = [0; NB];
        for j in 0..NB {
            temp[j] = state[i][(j - i + NB) % NB];
        }
        state[i].copy_from_slice(&temp);
    }
}

pub fn shift(state: &mut [[u8; NB]; 4]) {
    for i in 1..4 {
        let mut temp = [0; NB];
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

const BASE64_TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(input: &[u8], len: usize) -> String {
    let output_len = 4 * ((len + 2) / 3);
    let mut output = vec![0; output_len];

    let mut i = 0;
    while i < len {
        let octet_a = if i < len { input[i] } else { 0 };
        i += 1;
        let octet_b = if i < len { input[i] } else { 0 };
        i += 1;
        let octet_c = if i < len { input[i] } else { 0 };
        i += 1;

        let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | octet_c as u32;

        output.push(BASE64_TABLE[(triple >> 18) as usize]);
        output.push(BASE64_TABLE[(triple >> 12) as usize]);
        output.push(BASE64_TABLE[(triple >> 6) as usize]); 
        output.push(BASE64_TABLE[triple as usize]); 
    }

    for k in 0..(3 - (len % 3)) % 3 {
        output.pop();
    }

    unsafe { String::from_utf8_unchecked(output) }
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    g_mult_sse(_mm_set1_epi8(first), _mm_set1_epi8(second)).extract(0)
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut result = _mm_setzero_si128();
    for i in 0..8 {
        let hi_bit_set = _mm_test_epi8(first, _mm_set1_epi8(0x80));
        first = _mm_slli_epi8(first, 1);
        if _mm_movemask_epi8(hi_bit_set).ne(0) {
            first = _mm_xor_si128(first, _mm_set1_epi8(0x1B));
        }
        let mask = _mm_and_si128(_mm_set1_epi8(1), second);
        let temp = if _mm_movemask_epi8(mask).ne(0) {
            _mm_xor_si128(result, first)
        } else {
            result
        };
        result = _mm_srli_si128(temp, i);
        second = _mm_srli_epi8(second, 1);
    }
    result
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0; NB]; 4];
    for c in 0..NB {
        temp_state[0][c] = g_mult_sse_byte(0x02, state[0][c]) ^
                           g_mult_sse_byte(0x03, state[1][c]) ^
                           state[2][c] ^
                           state[3][c];
        temp_state[1][c] = state[0][c] ^
                           g_mult_sse_byte(0x02, state[1][c]) ^
                           g_mult_sse_byte(0x03, state[2][c]) ^
                           state[3][c];
        temp_state[2][c] = state[0][c] ^
                           state[1][c] ^
                           g_mult_sse_byte(0x02, state[2][c]) ^
                           g_mult_sse_byte(0x03, state[3][c]);
        temp_state[3][c] = g_mult_sse_byte(0x03, state[0][c]) ^
                           state[1][c] ^
                           state[2][c] ^
                           g_mult_sse_byte(0x02, state[3][c]);
    }
    state.copy_from_slice(&temp_state);
}
```

### FILE: src/cipher.rs

```rust
use crate::aes::{NB, NR};

pub fn cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state: [[u8; NB]; 4] = [
        [in_data[0], in_data[1], in_data[2], in_data[3]],
        [in_data[4], in_data[5], in_data[6], in_data[7]],
        [in_data[8], in_data[9], in_data[10], in_data[11]],
        [in_data[12], in_data[13], in_data[14], in_data[15]],
    ];

    add(&mut state, &w[0..4 * NB]);
    for round in 1..NR {
        inv_sub(&mut state);
        shift(&mut state);
        columns(&mut state);
        add(&mut state, &w[round * 4 * NB..(round + 1) * 4 * NB]);
    }
    inv_sub(&mut state);
    shift(&mut state);
    add(&mut state, &w[NR * 4 * NB..(NR + 1) * 4 * NB]);

    for i in 0..4 * NB {
        out[i] = state[i % 4][i / 4];
    }
}

pub fn inv_cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state: [[u8; NB]; 4] = [
        [in_data[0], in_data[1], in_data[2], in_data[3]],
        [in_data[4], in_data[5], in_data[6], in_data[7]],
        [in_data[8], in_data[9], in_data[10], in_data[11]],
        [in_data[12], in_data[13], in_data[14], in_data[15]],
    ];

    add(&mut state, &w[NR * 4 * NB..(NR + 1) * 4 * NB]);
    for round in (1..NR).rev() {
        inv_shift(&mut state);
        inv_sub(&mut state);
        add(&mut state, &w[round * 4 * NB..(round + 1) * 4 * NB]);
        inv_columns(&mut state);
    }
    inv_shift(&mut state);
    inv_sub(&mut state);
    add(&mut state, &w[0..4 * NB]);

    for i in 0..4 * NB {
        out[i] = state[i % 4][i / 4];
    }
}
```

### FILE: src/cipher_utils.rs

```rust
use crate::aes::{NB, NR};
use std::arch::x86_64::__m128i;

const SBOX: &[u8; 256] = &[
    0x63, 0x7C, 0x77, 0x7B, 0xF2, 0x6B, 0x6F, 0xC5, 0x30, 0x01, 0x67, 0x2B, 0xFE, 0xD7, 0xAB, 0x76,
    // ... (rest of the sbox values)
];

const RSBOX: &[u8; 256] = &[
    0x52, 0x09, 0x6A, 0xD5, 0x30, 0x36, 0xA5, 0x38, 0xBF, 0x40, 0xA3, 0x9E, 0x81, 0xF3, 0xD7, 0xFB,
    // ... (rest of the rsbox values)
];

const RCON: &[u8; 11] = &[0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1B, 0x36];

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set;
    let mut vec_p = _mm_setzero_si128();
    let mut vec_first = _mm_set1_epi8(first);
    for _ in 0..8 {
        if second & 1 != 0 {
            let vec_p_part = _mm_set1_epi8(p);
            vec_p = _mm_xor_si128(vec_p_part, vec_first);
            p = _mm_extract_epi8(vec_p, 0);
        }
        hi_bit_set = first & 0x80;
        first <<= 1;
        if hi_bit_set != 0 {
            first ^= 0x1B;
        }
        second >>= 1;
        vec_first = _mm_set1_epi8(first);
    }
    p
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let mut row = _mm_loadu_si128(&state[i][0] as *const _ as *const __m128i);
        let mut row_bytes = row.as_mut_ptr().cast::<u8>();
        for j in 0..NB {
            unsafe {
                row_bytes.add(j).write_unaligned(SBOX[*row_bytes.add(j)])
            }
        }
        _mm_storeu_si128(&state[i][0] as *const _ as *mut __m128i, row);
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let mut row = _mm_loadu_si128(&state[i][0] as *const _ as *const __m128i);
        let mut row_bytes = row.as_mut_ptr().cast::<u8>();
        for j in 0..NB {
            unsafe {
                row_bytes.add(j).write_unaligned(RSBOX[*row_bytes.add(j)])
            }
        }
        _mm_storeu_si128(&state[i][0] as *const _ as *mut __m128i, row);
    }
}
```

### FILE: src/keys.rs

```rust
use crate::aes::{NB, NR, NK};
use std::arch::x86_64::__m128i;

const SBOX: &[u8; 256] = &[
    0x63, 0x7C, 0x77, 0x7B, 0xF2, 0x6B, 0x6F, 0xC5, 0x30, 0x01, 0x67, 0x2B, 0xFE, 0xD7, 0xAB, 0x76,
    // ... (rest of the sbox values)
];

const RCON: &[u8; 11] = &[0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1B, 0x36];

pub fn add(state: &mut [[u8; NB]; 4], round_key: &[[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] ^= round_key[i][j];
        }
    }
}

pub fn expansion(key: &[u8; 4 * NK], w: &mut [u8; 4 * NB * (NR + 1)]) {
    let mut i = 0;
    let mut temp = _mm_setzero_si128();
    let mut temp_bytes = [0; 16];
    while i < 4 * NK {
        temp = _mm_loadu_si128(&key[i..i + 16].as_ptr().cast::<__m128i>());
        _mm_storeu_si128(&w[i..i + 16].as_ptr().cast::<__m128i>(), temp);
        i += 16;
    }

    i = 4 * NK;
    while i < 4 * NB * (NR + 1) {
        temp = _mm_loadu_si128(&w[4 * (i - 4)].as_ptr().cast::<__m128i>());
        if i % (4 * NK) == 0 {
            temp = _mm_shuffle_epi32(temp, _MM_SHUFFLE(3, 0, 1, 2));
            _mm_storeu_si128(&temp_bytes.as_ptr().cast::<__m128i>(), temp);
            for j in 0..4 {
                temp_bytes[j] = SBOX[temp_bytes[j]];
            }
            temp_bytes[0] ^= RCON[i / (4 * NK)];
            temp = _mm_loadu_si128(&temp_bytes.as_ptr().cast::<__m128i>());
        } else if NK > 6 && (i % (4 * NK) == 4) {
            _mm_storeu_si128(&temp_bytes.as_ptr().cast::<__m128i>(), temp);
            for j in 0..4 {
                temp_bytes[j] = SBOX[temp_bytes[j]];
                temp_bytes[j + 1] = SBOX[temp_bytes[j + 1]];
                temp_bytes[j + 2] = SBOX[temp_bytes[j + 2]];
                temp_bytes[j + 3] = SBOX[temp_bytes[j + 3]];
            }
            temp = _mm_loadu_si128(&temp_bytes.as_ptr().cast::<__m128i>());
        }

        let w_i_Nk = _mm_loadu_si128(&w[4 * (i - 4 * NK)].as_ptr().cast::<__m128i>());
        temp = _mm_xor_si128(temp, w_i_Nk);
        _mm_storeu_si128(&w[4 * i].as_ptr().cast::<__m128i>(), temp);

        i += 4;
    }
}
```

### FILE: src/matrix.rs

```rust
use crate::aes::{NB, NR};
use std::arch::x86_64::__m128i;

const SBOX: &[u8; 256] = &[
    0x63, 0x7C, 0x77, 0x7B, 0xF2, 0x6B, 0x6F, 0xC5, 0x30, 0x01, 0x67, 0x2B, 0xFE, 0xD7, 0xAB, 0x76,
    // ... (rest of the sbox values)
];

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0; NB]; 4];
    for c in 0..NB {
        temp_state[0][c] = g_mult_sse_byte(0x02, state[0][c]) ^
                           g_mult_sse_byte(0x03, state[1][c]) ^
                           state[2][c] ^
                           state[3][c];
        temp_state[1][c] = state[0][c] ^
                           g_mult_sse_byte(0x02, state[1][c]) ^
                           g_mult_sse_byte(0x03, state[2][c]) ^
                           state[3][c];
        temp_state[2][c] = state[0][c] ^
                           state[1][c] ^
                           g_mult_sse_byte(0x02, state[2][c]) ^
                           g_mult_sse_byte(0x03, state[3][c]);
        temp_state[3][c] = g_mult_sse_byte(0x03, state[0][c]) ^
                           state[1][c] ^
                           state[2][c] ^
                           g_mult_sse_byte(0x02, state[3][c]);
    }
    state.copy_from_slice(&temp_state);
}

fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    g_mult_sse(_mm_set1_epi8(first), _mm_set1_epi8(second)).extract(0)
}

fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut result = _mm_setzero_si128();
    for i in 0..8 {
        let hi_bit_set = _mm_test_epi8(first, _mm_set1_epi8(0x80));
        first = _mm_slli_epi8(first, 1);
        if _mm_movemask_epi8(hi_bit_set).ne(0) {
            first = _mm_xor_si128(first, _mm_set1_epi8(0x1B));
        }
        let mask = _mm_and_si128(_mm_set1_epi8(1), second);
        let temp = if _mm_movemask_epi8(mask).ne(0) {
            _mm_xor_si128(result, first)
        } else {
            result
        };
        result = _mm_srli_si128(temp, i);
        second = _mm_srli_epi8(second, 1);
    }
    result
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0; NB]; 4];
    for c in 0..NB {
        temp_state[0][c] = g_mult_sse_byte(0x0E, state[0][c]) ^
                           g_mult_sse_byte(0x0B, state[1][c]) ^
                           g_mult_sse_byte(0x0D, state[2][c]) ^
                           g_mult_sse_byte(0x09, state[3][c]);
        temp_state[1][c] = g_mult_sse_byte(0x09, state[0][c]) ^
                           g_mult_sse_byte(0x0E, state[1][c]) ^
                           g_mult_sse_byte(0x0B, state[2][c]) ^
                           g_mult_sse_byte(0x0D, state[3][c]);
        temp_state[2][c] = g_mult_sse_byte(0x0D, state[0][c]) ^
                           g_mult_sse_byte(0x09, state[1][c]) ^
                           g_mult_sse_byte(0x0E, state[2][c]) ^
                           g_mult_sse_byte(0x0B, state[3][c]);
        temp_state[3][c] = g_mult_sse_byte(0x0B, state[0][c]) ^
                           g_mult_sse_byte(0x0D, state[1][c]) ^
                           g_mult_sse_byte(0x09, state[2][c]) ^
                           g_mult_sse_byte(0x0E, state[3][c]);
    }
    state.copy_from_slice(&temp_state);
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
    output[input_len..].fill(pad_value);
    *output_len = padded_len;
}

pub fn remove_padding(input: &[u8], input_len: usize) -> usize {
    if input_len == 0 {
        return 0;
    }
    let pad_value = input[input_len - 1];
    if pad_value < 1 || pad_value > 16 {
        return input_len;
    }
    for i in input_len - pad_value..input_len {
        if input[i] != pad_value {
            return input_len;
        }
    }
    input_len - pad_value
}
```