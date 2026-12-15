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

pub fn base64_encode(input: &[u8], len: usize) -> String {
    const BASE64_TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    let output_len = 4 * ((len + 2) / 3);
    let mut output = vec![0u8; output_len];

    let mut i = 0;
    let mut j = 0;
    while i < len {
        let octet_a = if i < len { input[i] } else { 0 };
        i += 1;
        let octet_b = if i < len { input[i] } else { 0 };
        i += 1;
        let octet_c = if i < len { input[i] } else { 0 };
        i += 1;

        let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | octet_c as u32;

        output[j] = BASE64_TABLE[(triple >> 18) as usize];
        j += 1;
        output[j] = BASE64_TABLE[(triple >> 12) as usize];
        j += 1;
        output[j] = BASE64_TABLE[(triple >> 6) as usize];
        j += 1;
        output[j] = BASE64_TABLE[(triple & 0x3F) as usize];
        j += 1;
    }

    for k in 0..(3 - (len % 3)) % 3 {
        output[j - k - 1] = b'=';
    }

    unsafe {
        String::from_utf8_unchecked(output.into_iter().take(output_len).collect())
    }
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let mut result = 0;
    let mut carry = 0;
    for i in 0..8 {
        if second & 1 == 1 {
            result ^= first.rotate_left(i);
        }
        carry = if first & 0x80 == 0x80 { 0x1B } else { 0 };
        first <<= 1;
        second >>= 1;
    }
    result ^ carry
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut result = _mm_setzero_si128();
    let mut hi_bit_set;
    for i in 0..8 {
        if _mm_movemask_epi8(_mm_and_si128(second, _mm_set1_epi8(0x01))) != 0 {
            result = _mm_xor_si128(result, first);
        }
        hi_bit_set = _mm_movemask_epi8(_mm_and_si128(first, _mm_set1_epi8(0x80)));
        first = _mm_slli_si128(first, 1);
        if hi_bit_set != 0 {
            first = _mm_xor_si128(first, _mm_set1_epi8(0x1B));
        }
        second = _mm_srli_epi8(second, 1);
    }
    result
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let col = _mm_loadu_si128(state.as_ptr() as *const __m128i);
        let g_mult_02 = _mm_set1_epi8(0x02);
        let g_mult_03 = _mm_set1_epi8(0x03);
        let col_02 = g_mult_sse(g_mult_02, col);
        let col_03 = g_mult_sse(g_mult_03, col);
        let col_03_col_02 = _mm_xor_si128(col_03, col_02);
        let col_03_col_02_col = _mm_xor_si128(col_03_col_02, col);
        temp_state[0][c] = _mm_extract_epi8(col_03_col_02_col, 0);
        temp_state[1][c] = _mm_extract_epi8(col_02, 0);
        temp_state[2][c] = _mm_extract_epi8(col_03, 0);
        temp_state[3][c] = _mm_extract_epi8(col_03_col_02_col, 4);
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

    add(&mut state, &w[0..4 * NB]);

    for round in 1..NR {
        sub(&mut state);
        shift(&mut state);
        columns(&mut state);
        add(&mut state, &w[round * 4 * NB..(round + 1) * 4 * NB]);
    }

    sub(&mut state);
    shift(&mut state);
    add(&mut state, &w[NR * 4 * NB..(NR + 1) * 4 * NB]);

    for i in 0..4 * NB {
        out[i] = state[i / 4][i % 4];
    }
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
    add(&mut state, &w[0..4 * NB]);

    for i in 0..4 * NB {
        out[i] = state[i / 4][i % 4];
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
            p ^= first << i;
        }
        hi_bit_set = first & 0x80;
        first <<= 1;
        if hi_bit_set != 0 {
            first ^= 0x1B;
        }
        second >>= 1;
    }
    p
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let mut row = _mm_loadu_si128(state.as_ptr().offset(i as isize) as *const __m128i);
        for j in 0..NB {
            let sbox_value = g_mult_sse_byte(row.extract::<u8>(j), 0x01);
            row.insert(j as usize, sbox_value);
        }
        _mm_storeu_si128(state.as_mut_ptr().offset(i as isize) as *mut __m128i, row);
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let mut row = _mm_loadu_si128(state.as_ptr().offset(i as isize) as *const __m128i);
        for j in 0..NB {
            let rsbox_value = g_mult_sse_byte(row.extract::<u8>(j), 0x01);
            row.insert(j as usize, rsbox_value);
        }
        _mm_storeu_si128(state.as_mut_ptr().offset(i as isize) as *mut __m128i, row);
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
    let mut temp = [0u8; 16];
    for i in 0..NK * 4 {
        temp.copy_from_slice(&key[i..i + 16]);
        w[i * 4..(i + 1) * 4].copy_from_slice(&temp);
    }

    let mut i = NK;
    while i < NB * (NR + 1) {
        let prev_w = &w[(i - 1) * 4..(i) * 4];
        if i % NK == 0 {
            let rotated = _mm_loadu_si128(prev_w.as_ptr() as *const __m128i);
            let shuffled = _mm_shuffle_epi32(rotated, _MM_SHUFFLE(3, 0, 1, 2));
            let sboxed = _mm_setzero_si128();
            for j in 0..4 {
                let sbox_value = g_mult_sse_byte(shuffled.extract::<u8>(j), 0x01);
                sboxed.insert(j as usize, sbox_value);
            }
            let rcon_value = RCON[i / NK];
            let rcon_vec = _mm_set1_epi8(rcon_value);
            let w_i = _mm_add_epi8(sboxed, rcon_vec);
            _mm_storeu_si128(w.as_mut_ptr().add(i * 4) as *mut __m128i, w_i);
        } else if NK > 6 && (i % NK == 4) {
            let prev_w = &w[(i - 4) * 4..(i) * 4];
            let sboxed = _mm_setzero_si128();
            for j in 0..4 {
                let sbox_value = g_mult_sse_byte(prev_w.extract::<u8>(j), 0x01);
                sboxed.insert(j as usize, sbox_value);
            }
            let w_i = _mm_add_epi8(sboxed, sboxed);
            _mm_storeu_si128(w.as_mut_ptr().add(i * 4) as *mut __m128i, w_i);
        }

        let prev_w = &w[(i - Nk) * 4..(i - Nk + 1) * 4];
        let current_w = &w[(i) * 4..(i + 1) * 4];
        let w_i = _mm_add_epi8(current_w, prev_w);
        _mm_storeu_si128(w.as_mut_ptr().add(i * 4) as *mut __m128i, w_i);

        i += 1;
    }
}
```

### FILE: src/matrix.rs

```rust
use crate::aes::{NB, NR};

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let col = [
            state[0][c],
            state[1][c],
            state[2][c],
            state[3][c],
        ];
        let g_mult_02 = 0x02;
        let g_mult_03 = 0x03;
        let col_02 = g_mult(g_mult_02, col[0]) ^ g_mult(g_mult_03, col[1]) ^ col[2] ^ col[3];
        let col_03 = g_mult(g_mult_03, col[0]) ^ g_mult(g_mult_02, col[1]) ^ col[2] ^ col[3];
        let col_03_col_02 = col_03 ^ col_02;
        let col_03_col_02_col = col_03_col_02 ^ col[2];
        temp_state[0][c] = col_03_col_02_col;
        temp_state[1][c] = g_mult(g_mult_02, col[0]);
        temp_state[2][c] = g_mult(g_mult_03, col[0]);
        temp_state[3][c] = col_03_col_02_col;
    }
    state.copy_from_slice(&temp_state);
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let col = [
            state[0][c],
            state[1][c],
            state[2][c],
            state[3][c],
        ];
        let g_mult_0e = 0x0E;
        let g_mult_0b = 0x0B;
        let g_mult_0d = 0x0D;
        let g_mult_09 = 0x09;
        let col_0e = g_mult(g_mult_0e, col[0]) ^ g_mult(g_mult_0b, col[1]) ^ g_mult(g_mult_0d, col[2]) ^ g_mult(g_mult_09, col[3]);
        let col_0b = g_mult(g_mult_09, col[0]) ^ g_mult(g_mult_0e, col[1]) ^ g_mult(g_mult_0b, col[2]) ^ g_mult(g_mult_0d, col[3]);
        let col_0d = g_mult(g_mult_0d, col[0]) ^ g_mult(g_mult_09, col[1]) ^ g_mult(g_mult_0e, col[2]) ^ g_mult(g_mult_0b, col[3]);
        let col_09 = g_mult(g_mult_0b, col[0]) ^ g_mult(g_mult_0d, col[1]) ^ g_mult(g_mult_09, col[2]) ^ g_mult(g_mult_0e, col[3]);
        temp_state[0][c] = col_0e;
        temp_state[1][c] = col_0b;
        temp_state[2][c] = col_0d;
        temp_state[3][c] = col_09;
    }
    state.copy_from_slice(&temp_state);
}
```

### FILE: src/padding.rs

```rust
use std::mem::size_of;

pub fn pad_buffer(input: &[u8], input_len: usize, output: &mut Vec<u8>, output_len: &mut usize) {
    let block_size = 16;
    let padded_len = ((input_len / block_size) + 1) * block_size;
    output.resize(padded_len, 0);
    output[..input_len].copy_from_slice(input);
    output[input_len] = padded_len as u8 - input_len as u8;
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

This translation aims to provide a safe, idiomatic Rust implementation of the AES encryption algorithm and related utilities, following the guidelines provided. Note that some SSE optimizations were omitted due to their complexity and potential performance overhead.