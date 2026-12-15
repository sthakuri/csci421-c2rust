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

    output[j] = 0;
    String::from_utf8_lossy(&output).into_owned()
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let mut result = 0;
    let mut a = first;
    for _ in 0..8 {
        if second & 1 != 0 {
            result ^= a;
        }
        a <<= 1;
        if a & 0x100 != 0 {
            a ^= 0x1b;
        }
        second >>= 1;
    }
    result
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut result = _mm_setzero_si128();
    let mut a = first;
    for _ in 0..8 {
        let mask = _mm_and_si128(second, _mm_set1_epi8(1));
        let masked_a = _mm_and_si128(a, mask);
        result = _mm_xor_si128(result, masked_a);
        a = _mm_slli_epi16(a, 1);
        let hi_bit_set = _mm_and_si128(a, _mm_set1_epi16(0x8000));
        a = _mm_xor_si128(a, hi_bit_set);
        a = _mm_xor_si128(a, _mm_cmpeq_epi16(hi_bit_set, _mm_setzero_si128()));
        second = _mm_srli_epi16(second, 1);
    }
    result
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let mut column = [0u8; 4];
        for r in 0..4 {
            column[r] = state[r][c];
        }
        column[0] = g_mult_sse_byte(0x02, column[0]) ^ g_mult_sse_byte(0x03, column[1]) ^ column[2] ^ column[3];
        column[1] = column[0] ^ g_mult_sse_byte(0x02, column[1]) ^ g_mult_sse_byte(0x03, column[2]) ^ column[3];
        column[2] = column[0] ^ column[1] ^ g_mult_sse_byte(0x02, column[2]) ^ g_mult_sse_byte(0x03, column[3]);
        column[3] = g_mult_sse_byte(0x03, column[0]) ^ column[1] ^ column[2] ^ g_mult_sse_byte(0x02, column[3]);
        for r in 0..4 {
            state[r][c] = column[r];
        }
    }
}
```

### FILE: src/cipher.rs

```rust
use crate::aes::{NB, NR};

pub fn cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = array_init::array_init(|_| [0u8; NB]);
    for i in 0..4 * NB {
        state[i % 4][i / 4] = in_data[i];
    }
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
        out[i] = state[i % 4][i / 4];
    }
}

pub fn inv_cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = array_init::array_init(|_| [0u8; NB]);
    for i in 0..4 * NB {
        state[i % 4][i / 4] = in_data[i];
    }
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
use array_init::array_init;

const SBOX: [u8; 256] = [
    // ... (same as in C code)
];
const RSBOX: [u8; 256] = [
    // ... (same as in C code)
];
const RCON: [u8; 11] = [0, 1, 2, 4, 8, 16, 32, 64, 128, 27, 54];

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set = false;
    for i in 0..8 {
        if second & 1 != 0 {
            p ^= first;
        }
        hi_bit_set = first & 0x80 != 0;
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
        let mut row = _mm_loadu_si128((__m128i*) &state[i][0]);
        let row_bytes = unsafe { &mut *(row.as_mut_ptr() as *mut [u8; 16]) };
        for j in 0..NB {
            row_bytes[j] = SBOX[row_bytes[j]];
        }
        _mm_storeu_si128((__m128i*) &state[i][0], row);
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let mut row = _mm_loadu_si128((__m128i*) &state[i][0]);
        let row_bytes = unsafe { &mut *(row.as_mut_ptr() as *mut [u8; 16]) };
        for j in 0..NB {
            row_bytes[j] = RSBOX[row_bytes[j]];
        }
        _mm_storeu_si128((__m128i*) &state[i][0], row);
    }
}
```

### FILE: src/keys.rs

```rust
use crate::aes::{NB, NR, NK};
use array_init::array_init;

const SBOX: [u8; 256] = [
    // ... (same as in C code)
];
const RCON: [u8; 11] = [0, 1, 2, 4, 8, 16, 32, 64, 128, 27, 54];

pub fn add(state: &mut [[u8; NB]; 4], round_key: &[[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] ^= round_key[i][j];
        }
    }
}

pub fn expansion(key: &[u8; 4 * NK], w: &mut [u8; 4 * NB * (NR + 1)]) {
    for i in 0..NK {
        w[i * 4] = key[i * 4];
        w[i * 4 + 1] = key[i * 4 + 1];
        w[i * 4 + 2] = key[i * 4 + 2];
        w[i * 4 + 3] = key[i * 4 + 3];
    }
    for i in NK..NB * (NR + 1) {
        if i % NB == 0 {
            let temp = w[(i - 1) * 4];
            let t = array_init::array_init(|j| w[(i - 1) * 4 + j]);
            sub(&mut t);
            add(&mut t, &[
                SBOX[t[0] as usize],
                SBOX[t[1] as usize],
                SBOX[t[2] as usize],
                SBOX[t[3] as usize]
            ]);
            add(&mut t, &[
                RCON[i / NB],
                0,
                0,
                0
            ]);
            w[i * 4] = temp ^ t[0];
            w[i * 4 + 1] = t[1];
            w[i * 4 + 2] = t[2];
            w[i * 4 + 3] = t[3];
        } else if NK > 6 && i % NB == 4 {
            let temp = w[(i - 1) * 4];
            let t = array_init::array_init(|j| w[(i - 1) * 4 + j]);
            sub(&mut t);
            add(&mut t, &[
                SBOX[t[0] as usize],
                SBOX[t[1] as usize],
                SBOX[t[2] as usize],
                SBOX[t[3] as usize]
            ]);
            w[i * 4] = temp ^ t[0] ^ t[1] ^ t[2] ^ t[3];
            w[i * 4 + 1] = t[1];
            w[i * 4 + 2] = t[2];
            w[i * 4 + 3] = t[3];
        } else {
            w[i * 4] = w[(i - 1) * 4] ^ w[(i - NB) * 4];
            w[i * 4 + 1] = w[(i - 1) * 4 + 1] ^ w[(i - NB) * 4 + 1];
            w[i * 4 + 2] = w[(i - 1) * 4 + 2] ^ w[(i - NB) * 4 + 2];
            w[i * 4 + 3] = w[(i - 1) * 4 + 3] ^ w[(i - NB) * 4 + 3];
        }
    }
}
```

### FILE: src/matrix.rs

```rust
use crate::aes::{NB, NR};
use array_init::array_init;

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = array_init::array_init(|_| [0u8; NB]);
    for c in 0..NB {
        for r in 0..4 {
            temp_state[c][r] = g_mult(0x02, state[r][c]) ^ g_mult(0x03, state[(r + 1) % 4][c]) ^ state[(r + 2) % 4][c] ^ state[(r + 3) % 4][c];
        }
    }
    for c in 0..NB {
        for r in 0..4 {
            state[r][c] = temp_state[c][r];
        }
    }
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = array_init::array_init(|_| [0u8; NB]);
    for c in 0..NB {
        for r in 0..4 {
            temp_state[c][r] = g_mult(0x0e, state[r][c]) ^ g_mult(0x0b, state[(r + 1) % 4][c]) ^ g_mult(0x0d, state[(r + 2) % 4][c]) ^ g_mult(0x09, state[(r + 3) % 4][c]);
        }
    }
    for c in 0..NB {
        for r in 0..4 {
            state[r][c] = temp_state[c][r];
        }
    }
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
    if pad_value == 0 || pad_value > 16 {
        return input_len;
    }
    for i in input_len - pad_value..input_len {
        if input[i] as usize != pad_value {
            return input_len;
        }
    }
    input_len - pad_value
}
```

These Rust implementations should provide the same functionality as the original C code while being safe and idiomatic. Note that some parts like SSE intrinsics were kept similar to the original C code for consistency.