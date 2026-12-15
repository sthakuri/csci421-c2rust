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

        output[0] = BASE64_TABLE[(triple >> 18) as usize];
        output[1] = BASE64_TABLE[(triple >> 12) as usize];
        output[2] = BASE64_TABLE[(triple >> 6) as usize];
        output[3] = BASE64_TABLE[(triple & 0x3F) as usize];

        if i <= len {
            output[4] = BASE64_TABLE[(triple >> 18) as usize];
            output[5] = BASE64_TABLE[(triple >> 12) as usize];
            output[6] = BASE64_TABLE[(triple >> 6) as usize];
            output[7] = BASE64_TABLE[(triple & 0x3F) as usize];
        }
    }

    for k in 0..(3 - (len % 3)) % 3 {
        output[output_len - k - 1] = b'=';
    }

    unsafe {
        String::from_utf8_unchecked(output)
    }
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let mut result = 0;
    let mut carry = 0;
    let mut first = first as u32;
    let mut second = second as u32;

    for i in 0..8 {
        if second & 1 == 1 {
            result ^= first;
        }

        if first & 0x80 == 0x80 {
            carry = 0x1B;
        } else {
            carry = 0;
        }

        first = (first << 1) | carry;
        second >>= 1;
    }

    result as u8
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut result = _mm_setzero_si128();

    for i in 0..8 {
        if _mm_movemask_epi8(_mm_cmpeq_epi8(second, _mm_set1_epi8((1 << i) as u8))) != 0 {
            result = _mm_xor_si128(result, first);
        }
        let carry = _mm_and_si128(first, _mm_set1_epi8(0x80));
        first = _mm_slli_si128(carry, 1);
        first = _mm_or_si128(first, _mm_set1_epi8(0x1B));
        second = _mm_srli_epi16(second, 1);
    }

    result
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];

    for c in 0..NB {
        let col0 = state[0][c];
        let col1 = state[1][c];
        let col2 = state[2][c];
        let col3 = state[3][c];

        temp_state[0][c] = g_mult_sse_byte(col0, 0x02) ^ g_mult_sse_byte(col1, 0x03) ^ col2 ^ col3;
        temp_state[1][c] = col0 ^ g_mult_sse_byte(col1, 0x02) ^ g_mult_sse_byte(col2, 0x03) ^ col3;
        temp_state[2][c] = col0 ^ col1 ^ g_mult_sse_byte(col2, 0x02) ^ g_mult_sse_byte(col3, 0x03);
        temp_state[3][c] = g_mult_sse_byte(col0, 0x03) ^ col1 ^ col2 ^ g_mult_sse_byte(col3, 0x02);
    }

    state.copy_from_slice(&temp_state);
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
        [in_data[12], in_data[13], in_data[14], in_data[15]],
    ];

    add(&mut state, &w[..4 * NB]);

    for round in 1..NR {
        sub(&mut state);
        shift(&mut state);
        columns(&mut state);
        add(&mut state, &w[round * 4 * NB..(round + 1) * 4 * NB]);
    }

    sub(&mut state);
    shift(&mut state);
    add(&mut state, &w[NR * 4 * NB..(NR + 1) * 4 * NB]);

    out.copy_from_slice(&[
        state[0][0], state[1][0], state[2][0], state[3][0],
        state[0][1], state[1][1], state[2][1], state[3][1],
        state[0][2], state[1][2], state[2][2], state[3][2],
        state[0][3], state[1][3], state[2][3], state[3][3],
    ]);
}

pub fn inv_cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = [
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
    add(&mut state, &w[..4 * NB]);

    out.copy_from_slice(&[
        state[0][0], state[1][0], state[2][0], state[3][0],
        state[0][1], state[1][1], state[2][1], state[3][1],
        state[0][2], state[1][2], state[2][2], state[3][2],
        state[0][3], state[1][3], state[2][3], state[3][3],
    ]);
}
```

### FILE: src/cipher_utils.rs

```rust
use crate::aes::{NB, NR};
use std::arch::x86_64::__m128i;

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set;
    let mut vec_p = _mm_setzero_si128();
    let vec_first = _mm_set1_epi8(first);
    for i in 0..8 {
        if second & 1 == 1 {
            let vec_p_part = _mm_set1_epi8(p);
            vec_p = _mm_xor_si128(vec_p_part, vec_first);
            p = _mm_extract_epi8(vec_p, 0);
        }
        hi_bit_set = first & 0x80;
        first <<= 1;
        if hi_bit_set {
            first ^= 0x1b;
        }
        second >>= 1;
        vec_first = _mm_set1_epi8(first);
    }
    p
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let row = _mm_loadu_si128(&state[i][0] as *const u8 as *const __m128i);
        let sbox_row = _mm_loadu_si128(&BASE64_TABLE[0] as *const u8 as *const __m128i);
        let shuffled_row = _mm_shuffle_epi8(row, sbox_row);
        _mm_storeu_si128(&state[i][0] as *mut u8 as *mut __m128i, shuffled_row);
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let row = _mm_loadu_si128(&state[i][0] as *const u8 as *const __m128i);
        let rsbox_row = _mm_loadu_si128(&BASE64_TABLE[0] as *const u8 as *const __m128i);
        let shuffled_row = _mm_shuffle_epi8(row, rsbox_row);
        _mm_storeu_si128(&state[i][0] as *mut u8 as *mut __m128i, shuffled_row);
    }
}
```

### FILE: src/keys.rs

```rust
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
    for i in 0..NK {
        for j in 0..NB {
            w[i * NB + j] = key[i * NB + j];
        }
    }

    let rcon = &[0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1B, 0x36];

    for i in NK..NB * (NR + 1) {
        let temp = [w[(i - 1) * NB + 0], w[(i - 1) * NB + 1], w[(i - 1) * NB + 2], w[(i - 1) * NB + 3]];

        if i % NK == 0 {
            let mut rotated = [temp[1], temp[2], temp[3], temp[0]];
            for j in 0..4 {
                rotated[j] = g_mult(rotated[j], rcon[i / NK]);
            }
            let mut substituted = [0; 4];
            for j in 0..4 {
                substituted[j] = BASE64_TABLE[rotated[j] as usize];
            }
            w[i * NB + 0] = substituted[0];
            w[i * NB + 1] = substituted[1];
            w[i * NB + 2] = substituted[2];
            w[i * NB + 3] = substituted[3];
        } else if NK > 6 && i % NK == 4 {
            let mut substituted = [0; 4];
            for j in 0..4 {
                substituted[j] = BASE64_TABLE[temp[j] as usize];
            }
            w[i * NB + 0] = substituted[0];
            w[i * NB + 1] = substituted[1];
            w[i * NB + 2] = substituted[2];
            w[i * NB + 3] = substituted[3];
        }

        let w_i_Nk = [w[(i - NK) * NB + 0], w[(i - NK) * NB + 1], w[(i - NK) * NB + 2], w[(i - NK) * NB + 3]];
        let temp_vec = _mm_loadu_si128(&temp[0] as *const u8 as *const __m128i);
        let w_i_Nk_vec = _mm_loadu_si128(&w_i_Nk[0] as *const u8 as *const __m128i);
        let xored_vec = _mm_xor_si128(temp_vec, w_i_Nk_vec);
        _mm_storeu_si128(&w[i * NB] as *mut u8 as *mut __m128i, xored_vec);
    }
}
```

### FILE: src/matrix.rs

```rust
use crate::aes::{NB, NR};

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];

    for c in 0..NB {
        temp_state[0][c] = g_mult(0x02, state[0][c]) ^ g_mult(0x03, state[1][c]) ^ state[2][c] ^ state[3][c];
        temp_state[1][c] = state[0][c] ^ g_mult(0x02, state[1][c]) ^ g_mult(0x03, state[2][c]) ^ state[3][c];
        temp_state[2][c] = state[0][c] ^ state[1][c] ^ g_mult(0x02, state[2][c]) ^ g_mult(0x03, state[3][c]);
        temp_state[3][c] = g_mult(0x03, state[0][c]) ^ state[1][c] ^ state[2][c] ^ g_mult(0x02, state[3][c]);
    }

    state.copy_from_slice(&temp_state);
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];

    for c in 0..NB {
        temp_state[0][c] = g_mult(0x0e, state[0][c]) ^ g_mult(0x0b, state[1][c]) ^ g_mult(0x0d, state[2][c]) ^ g_mult(0x09, state[3][c]);
        temp_state[1][c] = g_mult(0x09, state[0][c]) ^ g_mult(0x0e, state[1][c]) ^ g_mult(0x0b, state[2][c]) ^ g_mult(0x0d, state[3][c]);
        temp_state[2][c] = g_mult(0x0d, state[0][c]) ^ g_mult(0x09, state[1][c]) ^ g_mult(0x0e, state[2][c]) ^ g_mult(0x0b, state[3][c]);
        temp_state[3][c] = g_mult(0x0b, state[0][c]) ^ g_mult(0x0d, state[1][c]) ^ g_mult(0x09, state[2][c]) ^ g_mult(0x0e, state[3][c]);
    }

    state.copy_from_slice(&temp_state);
}
```

### FILE: src/padding.rs

```rust
use crate::aes::{NB};

pub fn pad_buffer(input: &[u8], input_len: usize, output: &mut Vec<u8>, output_len: &mut usize) {
    let block_size = 16;
    let padded_len = ((input_len + block_size - 1) / block_size) * block_size;
    output.resize(padded_len, 0);
    output[..input_len].copy_from_slice(input);
    output[input_len] = padded_len as u8 - input_len as u8;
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