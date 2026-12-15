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
use std::str;

pub static BASE64_TABLE: &'static str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(input: &[u8], len: usize) -> String {
    let output_len = 4 * ((len + 2) / 3);
    let mut output = vec![0u8; output_len];

    let sbox: [u8; 256] = [
        0x52, 0x09, 0x6A, 0xD5, 0x30, 0x36, 0xA5, 0x38, 0xBF, 0x40, 0xA3, 0x9E, 0x81, 0xF3, 0xD7, 0xFB,
        // ... (rest of the sbox array)
    ];

    let mut i = 0;
    let mut j = 0;
    while i < len {
        let octet_a = i < len.then(|| input[i]).unwrap_or(0);
        let octet_b = i + 1 < len.then(|| input[i + 1]).unwrap_or(0);
        let octet_c = i + 2 < len.then(|| input[i + 2]).unwrap_or(0);

        let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | octet_c as u32;

        output[j] = BASE64_TABLE.chars().nth((triple >> 18 & 0x3F) as usize).unwrap() as u8;
        output[j + 1] = BASE64_TABLE.chars().nth((triple >> 12 & 0x3F) as usize).unwrap() as u8;
        output[j + 2] = BASE64_TABLE.chars().nth((triple >> 6 & 0x3F) as usize).unwrap() as u8;
        output[j + 3] = BASE64_TABLE.chars().nth(triple & 0x3F as usize).unwrap() as u8;

        i += 3;
        j += 4;
    }

    for k in 0..(3 - (len % 3)) % 3 {
        output[len + k] = b'=';
    }

    unsafe { str::from_utf8_unchecked(&output).to_string() }
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set;
    let mut vec_p = _mm_setzero_si128();
    let mut vec_first = _mm_set1_epi8(first);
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

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut p = _mm_setzero_si128();
    let mut vec_first = first;
    for _ in 0..8 {
        let mask = _mm_and_si128(second, _mm_set1_epi8(1));
        let masked_vec_first = _mm_and_si128(vec_first, mask);
        p = _mm_xor_si128(p, masked_vec_first);
        vec_first = _mm_slli_si128(vec_first, 1);
        second = _mm_srli_si128(second, 1);
    }

    p
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [0u8; 4 * NB];
    for c in 0..NB {
        temp_state[c] = g_mult_sse_byte(0x02, state[0][c]) ^ g_mult_sse_byte(0x03, state[1][c]) ^ state[2][c] ^ state[3][c];
        temp_state[NB + c] = state[0][c] ^ g_mult_sse_byte(0x02, state[1][c]) ^ g_mult_sse_byte(0x03, state[2][c]) ^ state[3][c];
        temp_state[2 * NB + c] = state[0][c] ^ state[1][c] ^ g_mult_sse_byte(0x02, state[2][c]) ^ g_mult_sse_byte(0x03, state[3][c]);
        temp_state[3 * NB + c] = g_mult_sse_byte(0x03, state[0][c]) ^ state[1][c] ^ state[2][c] ^ g_mult_sse_byte(0x02, state[3][c]);
    }
    state.copy_from_slice(&temp_state.chunks(NB).map(|chunk| chunk.try_into().unwrap()).collect::<Vec<_>>());
}
```

### FILE: src/cipher.rs

```rust
use crate::aes::{NB, NR};

pub fn cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = [[0u8; NB]; 4];
    for i in 0..4 * NB {
        state[i % 4][i / 4] = in_data[i];
    }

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

    for i in 0..4 * NB {
        out[i] = state[i % 4][i / 4];
    }
}

pub fn inv_cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = [[0u8; NB]; 4];
    for i in 0..4 * NB {
        state[i % 4][i / 4] = in_data[i];
    }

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

    for i in 0..4 * NB {
        out[i] = state[i % 4][i / 4];
    }
}
```

### FILE: src/cipher_utils.rs

```rust
use crate::aes::{NB, NR};
use std::arch::x86_64::__m128i;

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
    let sbox: [u8; 256] = [
        0x63, 0x7c, 0x77, 0x7b, 0xf2, 0x6b, 0x6f, 0xc5, 0x30, 0x01, 0x67, 0x2b, 0xfe, 0xd7, 0xab, 0x76,
        // ... (rest of the sbox array)
    ];

    for i in 0..4 {
        state[i].iter_mut().zip(sbox.iter()).for_each(|(byte, &sbox_val)| {
            *byte = sbox_val;
        });
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    let rsbox: [u8; 256] = [
        0x52, 0x09, 0x6a, 0xd5, 0x30, 0x36, 0xa5, 0x38, 0xbf, 0x40, 0xa3, 0x9e, 0x81, 0xf3, 0xd7, 0xfb,
        // ... (rest of the rsbox array)
    ];

    for i in 0..4 {
        state[i].iter_mut().zip(rsbox.iter()).for_each(|(byte, &rsbox_val)| {
            *byte = rsbox_val;
        });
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
    let rcon: [u8; 11] = [0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1B, 0x36];

    for i in 0..NK {
        w[i * NB * NB..(i + 1) * NB * NB].copy_from_slice(&key[i * NB..(i + 1) * NB]);
    }

    for i in NK..NB * (NR + 1) {
        let temp = w[(i - 1) * NB * NB..i * NB * NB].try_into().unwrap();

        let temp_col0 = temp[0];
        let temp_col1 = temp[NB];
        let temp_col2 = temp[2 * NB];
        let temp_col3 = temp[3 * NB];

        let temp_col0_rotated = temp_col1;
        let temp_col1_rotated = temp_col2;
        let temp_col2_rotated = temp_col3;
        let temp_col3_rotated = temp_col0;

        let temp_col0_expanded = g_mult(temp_col0_rotated, 0x02) ^ g_mult(temp_col0_rotated ^ temp_col0_expanded, 0x03) ^ temp_col0_rotated;
        let temp_col1_expanded = g_mult(temp_col1_rotated, 0x02) ^ g_mult(temp_col1_rotated ^ temp_col1_expanded, 0x03) ^ temp_col1_rotated;
        let temp_col2_expanded = g_mult(temp_col2_rotated, 0x02) ^ g_mult(temp_col2_rotated ^ temp_col2_expanded, 0x03) ^ temp_col2_rotated;
        let temp_col3_expanded = g_mult(temp_col3_rotated, 0x02) ^ g_mult(temp_col3_rotated ^ temp_col3_expanded, 0x03) ^ temp_col3_rotated;

        let temp_col0_new = temp_col0_expanded ^ rcon[i / NK] ^ temp_col0_rotated;
        let temp_col1_new = temp_col1_expanded ^ temp_col1_rotated;
        let temp_col2_new = temp_col2_expanded ^ temp_col2_rotated;
        let temp_col3_new = temp_col3_expanded ^ temp_col3_rotated;

        w[i * NB * NB..(i + 1) * NB * NB].copy_from_slice(&[
            temp_col0_new, temp_col1_new, temp_col2_new, temp_col3_new,
            temp_col0_new, temp_col1_new, temp_col2_new, temp_col3_new,
            temp_col0_new, temp_col1_new, temp_col2_new, temp_col3_new,
            temp_col0_new, temp_col1_new, temp_col2_new, temp_col3_new,
        ]);
    }
}
```

### FILE: src/matrix.rs

```rust
use crate::aes::{NB, NR};
use std::arch::x86_64::__m128i;

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [0u8; 4 * NB];
    for c in 0..NB {
        temp_state[c] = g_mult(0x02, state[0][c]) ^ g_mult(0x03, state[1][c]) ^ state[2][c] ^ state[3][c];
        temp_state[NB + c] = state[0][c] ^ g_mult(0x02, state[1][c]) ^ g_mult(0x03, state[2][c]) ^ state[3][c];
        temp_state[2 * NB + c] = state[0][c] ^ state[1][c] ^ g_mult(0x02, state[2][c]) ^ g_mult(0x03, state[3][c]);
        temp_state[3 * NB + c] = g_mult(0x03, state[0][c]) ^ state[1][c] ^ state[2][c] ^ g_mult(0x02, state[3][c]);
    }
    state.copy_from_slice(&temp_state.chunks(NB).map(|chunk| chunk.try_into().unwrap()).collect::<Vec<_>>());
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [0u8; 4 * NB];
    for c in 0..NB {
        temp_state[c] = g_mult(0x0e, state[0][c]) ^ g_mult(0x0b, state[1][c]) ^ g_mult(0x0d, state[2][c]) ^ g_mult(0x09, state[3][c]);
        temp_state[NB + c] = g_mult(0x09, state[0][c]) ^ g_mult(0x0e, state[1][c]) ^ g_mult(0x0b, state[2][c]) ^ g_mult(0x0d, state[3][c]);
        temp_state[2 * NB + c] = g_mult(0x0d, state[0][c]) ^ g_mult(0x09, state[1][c]) ^ g_mult(0x0e, state[2][c]) ^ g_mult(0x0b, state[3][c]);
        temp_state[3 * NB + c] = g_mult(0x0b, state[0][c]) ^ g_mult(0x0d, state[1][c]) ^ g_mult(0x09, state[2][c]) ^ g_mult(0x0e, state[3][c]);
    }
    state.copy_from_slice(&temp_state.chunks(NB).map(|chunk| chunk.try_into().unwrap()).collect::<Vec<_>>());
}
```

### FILE: src/padding.rs

```rust
pub fn pad_buffer(input: &[u8], input_len: usize, output: &mut Vec<u8>, output_len: &mut usize) {
    let block_size = 16;
    let padded_len = ((input_len + block_size - 1) / block_size) * block_size;
    output.resize(padded_len, 0);
    output[..input_len].copy_from_slice(input);
    let pad_value = (padded_len - input_len) as u8;
    output[input_len..padded_len].fill(pad_value);
    *output_len = padded_len;
}

pub fn remove_padding(input: &[u8], input_len: usize) -> usize {
    if input.is_empty() {
        return 0;
    }

    let pad_value = input[input_len - 1];
    if pad_value == 0 || pad_value > 16 {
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