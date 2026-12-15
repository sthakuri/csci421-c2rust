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
use std::str;
const BASE64_TABLE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn base64_encode(input: &[u8], len: usize) -> String {
    let output_len = 4 * ((len + 2) / 3);
    let mut output = vec![0u8; output_len];

    let base64_table_bytes = BASE64_TABLE.as_bytes();

    let mut i = 0;
    let mut j = 0;
    while i < len {
        let octet_a = i < len as usize ? input[i] : 0;
        let octet_b = i + 1 < len as usize ? input[i + 1] : 0;
        let octet_c = i + 2 < len as usize ? input[i + 2] : 0;

        let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | octet_c as u32;

        output[j] = base64_table_bytes[(triple >> 18) as usize];
        output[j + 1] = base64_table_bytes[(triple >> 12) as usize];
        output[j + 2] = base64_table_bytes[(triple >> 6) as usize];
        output[j + 3] = base64_table_bytes[(triple & 0x3F) as usize];

        i += 3;
        j += 4;
    }

    for k in 0..(3 - (len % 3)) % 3 {
        output[j - 1 - k] = b'=';
    }

    unsafe {
        str::from_utf8_unchecked(&output).to_string()
    }
}
pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let first = i32::from(first);
    let second = i32::from(second);
    let result = first.wrapping_mul(second) & 0xFF;
    result as u8
}
pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut result = _mm_setzero_si128();
    let mut carry = _mm_setzero_si128();
    for _ in 0..8 {
        let byte = _mm_extract_epi8(first, 0);
        let temp = _mm_mullo_epi8(byte, second);
        result = _mm_add_epi8(result, temp);
        carry = _mm_or_si128(carry, _mm_and_si128(_mm_srai_epi16(temp, 7), _mm_set1_epi8(0x1B)));
        first = _mm_srli_si128(first, 1);
    }
    result = _mm_add_epi8(result, carry);
    result = _mm_and_si128(result, _mm_set1_epi8(0xFF));
    result
}
pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let col = _mm_loadu_si128(&state[0][c] as *const _ as *const __m128i);
        let g_mult_02 = g_mult_sse(col, _mm_set1_epi8(0x02));
        let g_mult_03 = g_mult_sse(col, _mm_set1_epi8(0x03));
        temp_state[0][c] = _mm_extract_epi8(g_mult_02, 0) ^ _mm_extract_epi8(g_mult_03, 0) ^ _mm_extract_epi8(col, 0) ^ _mm_extract_epi8(col, 1);
        temp_state[1][c] = _mm_extract_epi8(col, 0) ^ _mm_extract_epi8(g_mult_02, 0) ^ _mm_extract_epi8(g_mult_03, 0) ^ _mm_extract_epi8(col, 1);
        temp_state[2][c] = _mm_extract_epi8(col, 0) ^ _mm_extract_epi8(col, 1) ^ _mm_extract_epi8(g_mult_02, 0) ^ _mm_extract_epi8(g_mult_03, 0);
        temp_state[3][c] = _mm_extract_epi8(g_mult_03, 0) ^ _mm_extract_epi8(col, 0) ^ _mm_extract_epi8(col, 1) ^ _mm_extract_epi8(g_mult_02, 0);
    }
    state.copy_from_slice(&temp_state);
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
    add(&mut state, &w[0]);
    for round in 1..NR {
        sub(&mut state);
        shift(&mut state);
        columns_sse(&mut state);
        add(&mut state, &w[round * 4 * NB]);
    }
    sub(&mut state);
    shift(&mut state);
    add(&mut state, &w[NR * 4 * NB]);
    for i in 0..4 * NB {
        out[i] = state[i % 4][i / 4];
    }
}
pub fn inv_cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = [[0u8; NB]; 4];
    for i in 0..4 * NB {
        state[i % 4][i / 4] = in_data[i];
    }
    add(&mut state, &w[NR * 4 * NB]);
    for round in (1..NR).rev() {
        inv_shift(&mut state);
        inv_sub(&mut state);
        add(&mut state, &w[round * 4 * NB]);
        inv_columns_sse(&mut state);
    }
    inv_shift(&mut state);
    inv_sub(&mut state);
    add(&mut state, &w[0]);
    for i in 0..4 * NB {
        out[i] = state[i % 4][i / 4];
    }
}
```

### FILE: src/cipher_utils.rs

```rust
use crate::aes::{NB, NR};
pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set;
    for _ in 0..8 {
        if second & 1 == 1 {
            p ^= first;
        }
        hi_bit_set = first & 0x80;
        first = (first << 1) % 0x101;
        if hi_bit_set == 0x80 {
            first ^= 0x1B;
        }
        second >>= 1;
    }
    p
}
pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let row = _mm_loadu_si128(&state[i][0] as *const _ as *const __m128i);
        let mut row_bytes = [0u8; 16];
        _mm_storeu_si128(row_bytes.as_mut_ptr() as *mut __m128i, row);
        for j in 0..NB {
            row_bytes[j] = g_mult_sse_byte(row_bytes[j], 0x63);
        }
        _mm_storeu_si128(&state[i][0] as *mut _ as *mut __m128i, _mm_loadu_si128(row_bytes.as_ptr() as *const __m128i));
    }
}
pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let row = _mm_loadu_si128(&state[i][0] as *const _ as *const __m128i);
        let mut row_bytes = [0u8; 16];
        _mm_storeu_si128(row_bytes.as_mut_ptr() as *mut __m128i, row);
        for j in 0..NB {
            row_bytes[j] = g_mult_sse_byte(row_bytes[j], 0x0E);
        }
        _mm_storeu_si128(&state[i][0] as *mut _ as *mut __m128i, _mm_loadu_si128(row_bytes.as_ptr() as *const __m128i));
    }
}
```

### FILE: src/keys.rs

```rust
use crate::aes::{NB, NR, NK};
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
    for i in 0..NK {
        w[i * 4 + 4] = w[i * 4];
        w[i * 4 + 5] = w[i * 4 + 1];
        w[i * 4 + 6] = w[i * 4 + 2];
        w[i * 4 + 7] = w[i * 4 + 3];
    }
    let mut i = NK * 4;
    while i < NB * (NR + 1) * 4 {
        temp.copy_from_slice(&w[(i - 4)..(i - 4 + 4)]);
        if i % (NB * 4) == 0 {
            temp[0] = g_mult_sse_byte(temp[0], 0x02) ^ g_mult_sse_byte(temp[1], 0x03) ^ g_mult_sse_byte(temp[2], 0x01) ^ g_mult_sse_byte(temp[3], 0x01);
            temp[1] = g_mult_sse_byte(temp[0], 0x01) ^ g_mult_sse_byte(temp[1], 0x02) ^ g_mult_sse_byte(temp[2], 0x03) ^ g_mult_sse_byte(temp[3], 0x01);
            temp[2] = g_mult_sse_byte(temp[0], 0x01) ^ g_mult_sse_byte(temp[1], 0x01) ^ g_mult_sse_byte(temp[2], 0x02) ^ g_mult_sse_byte(temp[3], 0x03);
            temp[3] = g_mult_sse_byte(temp[0], 0x03) ^ g_mult_sse_byte(temp[1], 0x01) ^ g_mult_sse_byte(temp[2], 0x01) ^ g_mult_sse_byte(temp[3], 0x02);
            temp[0] ^= Rcon[i / (NB * 4)];
        } else if NK > 6 && (i % (NB * 4)) == (4 * NK) {
            temp[0] = g_mult_sse_byte(temp[0], 0x02) ^ g_mult_sse_byte(temp[1], 0x02) ^ g_mult_sse_byte(temp[2], 0x02) ^ g_mult_sse_byte(temp[3], 0x02);
            temp[1] = g_mult_sse_byte(temp[0], 0x02) ^ g_mult_sse_byte(temp[1], 0x02) ^ g_mult_sse_byte(temp[2], 0x02) ^ g_mult_sse_byte(temp[3], 0x02);
            temp[2] = g_mult_sse_byte(temp[0], 0x02) ^ g_mult_sse_byte(temp[1], 0x02) ^ g_mult_sse_byte(temp[2], 0x02) ^ g_mult_sse_byte(temp[3], 0x02);
            temp[3] = g_mult_sse_byte(temp[0], 0x02) ^ g_mult_sse_byte(temp[1], 0x02) ^ g_mult_sse_byte(temp[2], 0x02) ^ g_mult_sse_byte(temp[3], 0x02);
        }
        w[i] = temp[0];
        w[i + 1] = temp[1];
        w[i + 2] = temp[2];
        w[i + 3] = temp[3];
        i += 4;
    }
}
```

### FILE: src/matrix.rs

```rust
use crate::aes::{NB, NR};
pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let col = _mm_loadu_si128(&state[0][c] as *const _ as *const __m128i);
        let g_mult_02 = g_mult_sse(col, _mm_set1_epi8(0x02));
        let g_mult_03 = g_mult_sse(col, _mm_set1_epi8(0x03));
        temp_state[0][c] = _mm_extract_epi8(g_mult_02, 0) ^ _mm_extract_epi8(g_mult_03, 0) ^ _mm_extract_epi8(col, 0) ^ _mm_extract_epi8(col, 1);
        temp_state[1][c] = _mm_extract_epi8(col, 0) ^ _mm_extract_epi8(g_mult_02, 0) ^ _mm_extract_epi8(g_mult_03, 0) ^ _mm_extract_epi8(col, 1);
        temp_state[2][c] = _mm_extract_epi8(col, 0) ^ _mm_extract_epi8(col, 1) ^ _mm_extract_epi8(g_mult_02, 0) ^ _mm_extract_epi8(g_mult_03, 0);
        temp_state[3][c] = _mm_extract_epi8(g_mult_03, 0) ^ _mm_extract_epi8(col, 0) ^ _mm_extract_epi8(col, 1) ^ _mm_extract_epi8(g_mult_02, 0);
    }
    state.copy_from_slice(&temp_state);
}
pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let col = _mm_loadu_si128(&state[0][c] as *const _ as *const __m128i);
        let g_mult_0e = g_mult_sse(col, _mm_set1_epi8(0x0E));
        let g_mult_0b = g_mult_sse(col, _mm_set1_epi8(0x0B));
        let g_mult_0d = g_mult_sse(col, _mm_set1_epi8(0x0D));
        let g_mult_09 = g_mult_sse(col, _mm_set1_epi8(0x09));
        temp_state[0][c] = _mm_extract_epi8(g_mult_0e, 0) ^ _mm_extract_epi8(g_mult_0b, 0) ^ _mm_extract_epi8(g_mult_0d, 0) ^ _mm_extract_epi8(g_mult_09, 0);
        temp_state[1][c] = _mm_extract_epi8(g_mult_09, 0) ^ _mm_extract_epi8(g_mult_0e, 0) ^ _mm_extract_epi8(g_mult_0b, 0) ^ _mm_extract_epi8(g_mult_0d, 0);
        temp_state[2][c] = _mm_extract_epi8(g_mult_0d, 0) ^ _mm_extract_epi8(g_mult_09, 0) ^ _mm_extract_epi8(g_mult_0e, 0) ^ _mm_extract_epi8(g_mult_0b, 0);
        temp_state[3][c] = _mm_extract_epi8(g_mult_0b, 0) ^ _mm_extract_epi8(g_mult_0d, 0) ^ _mm_extract_epi8(g_mult_09, 0) ^ _mm_extract_epi8(g_mult_0e, 0);
    }
    state.copy_from_slice(&temp_state);
}
```

### FILE: src/padding.rs

```rust
pub fn pad_buffer(input: &[u8], input_len: usize, output: &mut Vec<u8>, output_len: &mut usize) {
    let block_size = 16;
    let padded_len = ((input_len / block_size) + 1) * block_size;
    let mut padded_data = vec![0u8; padded_len];
    padded_data[..input_len].copy_from_slice(input);
    let pad_value = padded_len - input_len;
    padded_data[input_len..padded_len].fill(pad_value);
    *output = padded_data;
    *output_len = padded_len;
}
pub fn remove_padding(input: &[u8], input_len: usize) -> usize {
    if input.is_empty() {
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