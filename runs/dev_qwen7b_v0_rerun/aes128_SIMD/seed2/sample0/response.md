### FILE: src/aes.rs
```rust
pub const NB: usize = 4;
pub const NR: usize = 10;
pub const NK: usize = 4;
pub fn inv_shift(state: &mut [[u8; NB]; 4]) {
    for i in 1..4 {
        let mut temp = [0u8; NB];
        for j in 0..NB {
            temp[j] = state[i][(j + i) % NB];
        }
        state[i].copy_from_slice(&temp);
    }
}

pub fn shift(state: &mut [[u8; NB]; 4]) {
    for i in 1..4 {
        let mut temp = [0u8; NB];
        for j in 0..NB {
            temp[j] = state[i][(j - i + NB) % NB];
        }
        state[i].copy_from_slice(&temp);
    }
}
```

### FILE: src/base64.rs
```rust
use crate::aes::{NB};
use std::arch::x86_64::__m128i;
use std::mem::MaybeUninit;

pub fn base64_encode(input: &[u8], len: usize) -> String {
    const BASE64_TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let output_len = 4 * ((len + 2) / 3);
    let mut output = vec![0u8; output_len];
    let mut j = 0;
    for i in (0..len).step_by(3) {
        let octet_a = i + 1 < len then input[i] else 0;
        let octet_b = i + 2 < len then input[i + 1] else 0;
        let octet_c = i + 3 < len then input[i + 2] else 0;

        let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | octet_c as u32;

        output[j] = BASE64_TABLE[(triple >> 18) as usize];
        output[j + 1] = BASE64_TABLE[(triple >> 12) as usize];
        output[j + 2] = BASE64_TABLE[(triple >> 6) as usize];
        output[j + 3] = BASE64_TABLE[(triple & 0x3F) as usize];
        j += 4;
    }

    for k in (0..(3 - (len % 3)) % 3).rev() {
        output[j - 1 - k] = b'=';
    }

    String::from_utf8_lossy(&output).into_owned()
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let mut result = 0;
    let mut carry = 0;
    let mut multiplier = second as u16;
    for _ in 0..8 {
        if (multiplier & 1) != 0 {
            result ^= first as u16;
        }
        if result & 0x80 != 0 {
            carry = 0x1b;
        } else {
            carry = 0;
        }
        result = (result << 1) | carry;
        multiplier >>= 1;
    }
    result as u8
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut result = _mm_setzero_si128();
    let mut carry = _mm_setzero_si128();
    let mut multiplier = _mm_and_si128(second, _mm_set1_epi8(0x01));
    for _ in 0..8 {
        let mask = _mm_cmpeq_epi8(multiplier, _mm_setzero_si128());
        result = _mm_or_si128(result, _mm_and_si128(first, mask));
        carry = _mm_and_si128(_mm_cmpgt_epi8(first, _mm_setzero_si128()), mask);
        result = _mm_xor_si128(result, _mm_srli_si128(carry, 7));
        multiplier = _mm_srli_si128(multiplier, 1);
    }
    result
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    unsafe {
        let ptr = state.as_mut_ptr() as *mut __m128i;
        let ptr_temp = temp_state.as_mut_ptr() as *mut __m128i;
        for c in 0..NB {
            let col = _mm_setzero_si128();
            for r in 0..4 {
                let row = _mm_loadu_si128(ptr.add(r));
                let element = _mm_set1_epi8(g_mult_sse_byte((*row)[c], 0x02));
                col = _mm_xor_si128(col, element);
            }
            for r in 0..4 {
                let row = _mm_loadu_si128(ptr.add(r));
                let element = _mm_set1_epi8(g_mult_sse_byte((*row)[c], 0x03));
                col = _mm_xor_si128(col, element);
            }
            for r in 0..4 {
                let row = _mm_loadu_si128(ptr.add(r));
                let element = _mm_loadu_si128(ptr.add(r + 8));
                col = _mm_xor_si128(col, element);
            }
            for r in 0..4 {
                let row = _mm_loadu_si128(ptr.add(r));
                let element = _mm_loadu_si128(ptr.add(r + 16));
                col = _mm_xor_si128(col, element);
            }
            _mm_storeu_si128(ptr_temp.add(c), col);
        }
        state.copy_from_slice(&temp_state);
    }
}
```

### FILE: src/cipher.rs
```rust
use crate::aes::{NB, NR};
use std::arch::x86_64::__m128i;

pub fn cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = [[0u8; NB]; 4];
    for i in 0..(4 * NB) {
        state[i % 4][i / 4] = in_data[i];
    }
    add(&mut state, &w[0..(4 * NB)]);
    for round in 1..NR {
        sub(&mut state);
        shift(&mut state);
        columns_sse(&mut state);
        add(&mut state, &w[round * (4 * NB)..((round + 1) * 4 * NB)]);
    }
    sub(&mut state);
    shift(&mut state);
    add(&mut state, &w[NR * (4 * NB)..((NR + 1) * 4 * NB)]);
    for i in 0..(4 * NB) {
        out[i] = state[i % 4][i / 4];
    }
}

pub fn inv_cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = [[0u8; NB]; 4];
    for i in 0..(4 * NB) {
        state[i % 4][i / 4] = in_data[i];
    }
    add(&mut state, &w[NR * (4 * NB)..((NR + 1) * 4 * NB)]);
    for round in (1..NR).rev() {
        inv_shift(&mut state);
        inv_sub(&mut state);
        add(&mut state, &w[round * (4 * NB)..((round + 1) * 4 * NB)]);
        inv_columns_sse(&mut state);
    }
    inv_shift(&mut state);
    inv_sub(&mut state);
    add(&mut state, &w[0..(4 * NB)]);
    for i in 0..(4 * NB) {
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
        let mut row = _mm_loadu_si128(state[i].as_ptr() as *const __m128i);
        let sbox_row = load_sbox_row(i);
        row = _mm_xor_si128(row, sbox_row);
        _mm_storeu_si128(state[i].as_mut_ptr() as *mut __m128i, row);
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let mut row = _mm_loadu_si128(state[i].as_ptr() as *const __m128i);
        let rsbox_row = load_rsbox_row(i);
        row = _mm_xor_si128(row, rsbox_row);
        _mm_storeu_si128(state[i].as_mut_ptr() as *mut __m128i, row);
    }
}

fn load_sbox_row(row_index: usize) -> __m128i {
    let sbox = [
        0x63, 0x7c, 0x77, 0x7b, 0xf2, 0x6b, 0x6f, 0xc5, 0x30, 0x01, 0x67, 0x2b, 0xfe, 0xd7, 0xab, 0x76,
        // ... rest of the sbox data ...
    ];
    let mut row = [0u8; 16];
    for j in 0..4 {
        row[j * 4..(j + 1) * 4].copy_from_slice(&sbox[j * 4..(j + 1) * 4]);
    }
    _mm_loadu_si128(row.as_ptr() as *const __m128i)
}

fn load_rsbox_row(row_index: usize) -> __m128i {
    let rsbox = [
        0x52, 0x09, 0x6a, 0xd5, 0x30, 0x36, 0xa5, 0x38, 0xbf, 0x40, 0xa3, 0x9e, 0x81, 0xf3, 0xd7, 0xfb,
        // ... rest of the rsbox data ...
    ];
    let mut row = [0u8; 16];
    for j in 0..4 {
        row[j * 4..(j + 1) * 4].copy_from_slice(&rsbox[j * 4..(j + 1) * 4]);
    }
    _mm_loadu_si128(row.as_ptr() as *const __m128i)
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
        let mut temp = [0u8; 16];
        temp[..16].copy_from_slice(&key[i..i + 16]);
        w[i..i + 16].copy_from_slice(&temp);
        i += 16;
    }

    i = 4 * NK;
    while i < 4 * NB * (NR + 1) {
        let prev_w = &w[(i - 16)..(i - 4)];
        let mut new_w = [0u8; 16];

        if i % (4 * NK) == 0 {
            let sbox_prev_w = sbox(prev_w);
            let mut round_const = [0u8; 4];
            round_const[0] = RCON[i / (4 * NK)];
            new_w[0..4].copy_from_slice(&round_const);
            new_w[4..8].copy_from_slice(&sbox_prev_w[4..8]);
            new_w[8..12].copy_from_slice(&sbox_prev_w[8..12]);
            new_w[12..16].copy_from_slice(&sbox_prev_w[12..16]);
        } else if NK > 6 && i % (4 * NK) == 4 {
            let sbox_prev_w = sbox(&prev_w[4..8]);
            new_w[0..4].copy_from_slice(&prev_w[0..4]);
            new_w[4..8].copy_from_slice(&sbox_prev_w);
            new_w[8..12].copy_from_slice(&prev_w[8..12]);
            new_w[12..16].copy_from_slice(&prev_w[12..16]);
        } else {
            new_w.copy_from_slice(prev_w);
        }

        for j in 0..16 {
            w[i + j] = new_w[j];
        }

        i += 16;
    }
}

fn sbox(data: &[u8; 16]) -> [u8; 16] {
    let sbox = [
        0x63, 0x7c, 0x77, 0x7b, 0xf2, 0x6b, 0x6f, 0xc5, 0x30, 0x01, 0x67, 0x2b, 0xfe, 0xd7, 0xab, 0x76,
        // ... rest of the sbox data ...
    ];

    let mut result = [0u8; 16];
    for j in 0..16 {
        result[j] = sbox[data[j] as usize];
    }
    result
}

const RCON: &[u8] = &[0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1B, 0x36];
```

### FILE: src/matrix.rs
```rust
use crate::aes::{NB, NR};
use std::arch::x86_64::__m128i;

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        for r in 0..4 {
            temp_state[r][c] = g_mult_sse_byte(state[r][c], 0x02) ^
                               g_mult_sse_byte(state[(r + 1) % 4][c], 0x03) ^
                               state[(r + 2) % 4][c] ^
                               state[(r + 3) % 4][c];
        }
    }
    state.copy_from_slice(&temp_state);
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        for r in 0..4 {
            temp_state[r][c] = g_mult_sse_byte(state[r][c], 0x0E) ^
                               g_mult_sse_byte(state[(r + 1) % 4][c], 0x0B) ^
                               g_mult_sse_byte(state[(r + 2) % 4][c], 0x0D) ^
                               g_mult_sse_byte(state[(r + 3) % 4][c], 0x09);
        }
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
    output[padded_len - pad_value..].fill(pad_value as u8);
    *output_len = padded_len;
}

pub fn remove_padding(input: &[u8], input_len: usize) -> usize {
    if input_len == 0 {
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