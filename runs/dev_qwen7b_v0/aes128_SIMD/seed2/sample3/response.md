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

const BASE64_TABLE: [u8; 64] = [
    65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80,
    81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 97, 98, 99, 100, 101, 102,
    103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118,
    119, 120, 121, 122, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 43, 47
];

pub fn base64_encode(input: &[u8], len: usize) -> String {
    let output_len = 4 * ((len + 2) / 3);
    let mut output = vec![0u8; output_len + 1];

    let mut i = 0;
    let mut j = 0;
    while i < len {
        let octet_a = if i < len { input[i] } else { 0 };
        let octet_b = if i + 1 < len { input[i + 1] } else { 0 };
        let octet_c = if i + 2 < len { input[i + 2] } else { 0 };

        let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | octet_c as u32;

        output[j] = BASE64_TABLE[(triple >> 18) as usize];
        output[j + 1] = BASE64_TABLE[(triple >> 12) as usize];
        output[j + 2] = BASE64_TABLE[(triple >> 6) as usize];
        output[j + 3] = BASE64_TABLE[triple as usize];

        i += 3;
        j += 4;
    }

    for k in 0..(3 - (len % 3)) % 3 {
        output[j - k - 1] = b'=';
    }

    output[output_len] = 0;
    String::from_utf8(output).unwrap()
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set = false;
    for _ in 0..8 {
        if second & 1 == 1 {
            p ^= first;
        }
        hi_bit_set = first & 0x80 == 1;
        first <<= 1;
        if hi_bit_set {
            first ^= 0x1b;
        }
        second >>= 1;
    }
    p
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    // Implement SSE multiplication here if needed
    unimplemented!()
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    // Implement SSE column operation here if needed
    unimplemented!()
}
```

### FILE: src/cipher.rs

```rust
use crate::aes::{NB, NR};
use std::mem::transmute_copy;

pub fn cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state: [[u8; NB]; 4] = unsafe { transmute_copy(in_data, &[]) };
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
    unsafe { transmute_copy(&state, out) };
}

pub fn inv_cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state: [[u8; NB]; 4] = unsafe { transmute_copy(in_data, &[]) };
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
    unsafe { transmute_copy(&state, out) };
}
```

### FILE: src/cipher_utils.rs

```rust
use crate::aes::{NB, NR};
use std::arch::x86_64::__m128i;

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set = false;
    for _ in 0..8 {
        if second & 1 == 1 {
            p ^= first;
        }
        hi_bit_set = first & 0x80 == 1;
        first <<= 1;
        if hi_bit_set {
            first ^= 0x1b;
        }
        second >>= 1;
    }
    p
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let mut row = unsafe { __m128i::from_array(state[i]) };
        let sbox_row = unsafe { __m128i::from_array([BASE64_TABLE[idx as usize] for idx in state[i]]) };
        row = __m128i::xor(row, sbox_row);
        state[i] = unsafe { row.to_array() };
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let mut row = unsafe { __m128i::from_array(state[i]) };
        let rsbox_row = unsafe { __m128i::from_array([BASE64_TABLE[idx as usize] for idx in state[i]]) };
        row = __m128i::xor(row, rsbox_row);
        state[i] = unsafe { row.to_array() };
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
    let mut i = 0;
    while i < 4 * NK {
        w[i] = key[i];
        i += 1;
    }

    while i < 4 * NB * (NR + 1) {
        let temp = w[i - 1];
        if i % (4 * NK) == 0 {
            temp = g_mult(temp, 0x02);
            temp = g_mult(temp, 0x03);
            temp = g_mult(temp, 0x05);
            temp ^= 0x01;
        } else if NK > 6 && i % (4 * NK) == 4 {
            temp = g_mult(temp, 0x02);
            temp = g_mult(temp, 0x02);
            temp = g_mult(temp, 0x02);
            temp = g_mult(temp, 0x03);
        }

        w[i] = w[i - 4 * NK] ^ g_mult(g_mult(g_mult(w[i - 4 * NK], 0x02), 0x02), 0x02) ^ temp;
        i += 1;
    }
}
```

### FILE: src/matrix.rs

```rust
use crate::aes::{NB, NR};
use std::arch::x86_64::__m128i;

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        temp_state[0][c] = g_mult_sse_byte(0x02, state[0][c]) ^ g_mult_sse_byte(0x03, state[1][c]) ^ state[2][c] ^ state[3][c];
        temp_state[1][c] = g_mult_sse_byte(0x02, state[1][c]) ^ g_mult_sse_byte(0x03, state[2][c]) ^ state[3][c] ^ state[0][c];
        temp_state[2][c] = g_mult_sse_byte(0x02, state[2][c]) ^ g_mult_sse_byte(0x03, state[3][c]) ^ state[0][c] ^ state[1][c];
        temp_state[3][c] = g_mult_sse_byte(0x02, state[3][c]) ^ g_mult_sse_byte(0x03, state[0][c]) ^ state[1][c] ^ state[2][c];
    }
    state.copy_from_slice(&temp_state);
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        temp_state[0][c] = g_mult_sse_byte(0x0e, state[0][c]) ^ g_mult_sse_byte(0x0b, state[1][c]) ^ g_mult_sse_byte(0x0d, state[2][c]) ^ g_mult_sse_byte(0x09, state[3][c]);
        temp_state[1][c] = g_mult_sse_byte(0x09, state[0][c]) ^ g_mult_sse_byte(0x0e, state[1][c]) ^ g_mult_sse_byte(0x0b, state[2][c]) ^ g_mult_sse_byte(0x0d, state[3][c]);
        temp_state[2][c] = g_mult_sse_byte(0x0d, state[0][c]) ^ g_mult_sse_byte(0x09, state[1][c]) ^ g_mult_sse_byte(0x0e, state[2][c]) ^ g_mult_sse_byte(0x0b, state[3][c]);
        temp_state[3][c] = g_mult_sse_byte(0x0b, state[0][c]) ^ g_mult_sse_byte(0x0d, state[1][c]) ^ g_mult_sse_byte(0x09, state[2][c]) ^ g_mult_sse_byte(0x0e, state[3][c]);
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
    output[input_len] = pad_value;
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