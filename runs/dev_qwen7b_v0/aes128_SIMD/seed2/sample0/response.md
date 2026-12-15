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
        let part = _mm_and_si128(result, _mm_set1_epi8(0x80));
        if _mm_cmpneq_epi8(part, _mm_setzero_si128()) {
            result = _mm_xor_si128(result, _mm_and_si128(first, _mm_set1_epi8(0x01)));
        }
        carry = _mm_cmpeq_epi8(carry, _mm_setzero_si128());
        result = _mm_slli_si128(result, 1);
        result = _mm_or_si128(result, carry);
        multiplier = _mm_srli_epi16(multiplier, 1);
        first = _mm_and_si128(first, _mm_set1_epi8(0x80));
    }
    result
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let col = [
            _mm_loadu_si128(state.as_ptr().add(c)),
            _mm_loadu_si128(state.as_ptr().add(c).add(NB)),
            _mm_loadu_si128(state.as_ptr().add(c).add(2 * NB)),
            _mm_loadu_si128(state.as_ptr().add(c).add(3 * NB)),
        ];

        let res = [
            g_mult_sse(col[0], _mm_set1_epi8(0x02)),
            g_mult_sse(col[1], _mm_set1_epi8(0x03)),
            col[2],
            g_mult_sse(col[3], _mm_set1_epi8(0x03)),
        ];

        for i in 0..4 {
            _mm_storeu_si128(temp_state.as_mut_ptr().add(i).add(c), res[i]);
        }
    }

    for i in 0..4 {
        for c in 0..NB {
            state[i][c] = temp_state[c][i];
        }
    }
}
```

### FILE: src/cipher.rs
```rust
use crate::aes::{NB, NR};
use std::slice::from_raw_parts;

pub fn cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let state = from_raw_parts(in_data.as_ptr(), 4 * NB);
    let mut state_matrix = [[0u8; NB]; 4];
    for i in 0..4 {
        for j in 0..NB {
            state_matrix[i][j] = state[i * NB + j];
        }
    }

    add(&mut state_matrix, &w[..4 * NB]);
    for round in 1..NR {
        sub(&mut state_matrix);
        shift(&mut state_matrix);
        columns(&mut state_matrix);
        add(&mut state_matrix, &w[round * 4 * NB..(round + 1) * 4 * NB]);
    }
    sub(&mut state_matrix);
    shift(&mut state_matrix);
    add(&mut state_matrix, &w[NR * 4 * NB..(NR + 1) * 4 * NB]);

    for i in 0..4 {
        for j in 0..NB {
            out[i * NB + j] = state_matrix[i][j];
        }
    }
}

pub fn inv_cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let state = from_raw_parts(in_data.as_ptr(), 4 * NB);
    let mut state_matrix = [[0u8; NB]; 4];
    for i in 0..4 {
        for j in 0..NB {
            state_matrix[i][j] = state[i * NB + j];
        }
    }

    add(&mut state_matrix, &w[NR * 4 * NB..(NR + 1) * 4 * NB]);
    for round in (1..NR).rev() {
        inv_shift(&mut state_matrix);
        inv_sub(&mut state_matrix);
        add(&mut state_matrix, &w[round * 4 * NB..(round + 1) * 4 * NB]);
        inv_columns(&mut state_matrix);
    }
    inv_shift(&mut state_matrix);
    inv_sub(&mut state_matrix);
    add(&mut state_matrix, &w[0..4 * NB]);

    for i in 0..4 {
        for j in 0..NB {
            out[i * NB + j] = state_matrix[i][j];
        }
    }
}
```

### FILE: src/cipher_utils.rs
```rust
use crate::aes::{NB, NR};
use std::slice::from_raw_parts;

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut product = 0;
    let mut multiplier = second as u16;
    for _ in 0..8 {
        if (multiplier & 1) != 0 {
            product ^= first as u16;
        }
        if product & 0x80 != 0 {
            product = (product << 1) ^ 0x1B;
        } else {
            product = product << 1;
        }
        multiplier >>= 1;
    }
    product as u8
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let row = from_raw_parts(state[i].as_ptr(), NB);
        let mut row_vec = _mm_loadu_si128(row.as_ptr() as *const __m128i);
        for j in 0..NB {
            let sbox_val = unsafe { core::ptr::addr_of!(crate::aes::SBOX)[row_vec.extract(j) as usize] };
            row_vec.replace(j, sbox_val);
        }
        _mm_storeu_si128(state[i].as_mut_ptr() as *mut __m128i, row_vec);
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let row = from_raw_parts(state[i].as_ptr(), NB);
        let mut row_vec = _mm_loadu_si128(row.as_ptr() as *const __m128i);
        for j in 0..NB {
            let rsbox_val = unsafe { core::ptr::addr_of!(crate::aes::RSBOX)[row_vec.extract(j) as usize] };
            row_vec.replace(j, rsbox_val);
        }
        _mm_storeu_si128(state[i].as_mut_ptr() as *mut __m128i, row_vec);
    }
}
```

### FILE: src/keys.rs
```rust
use crate::aes::{NB, NR, NK};
use std::slice::from_raw_parts_mut;

pub fn add(state: &mut [[u8; NB]; 4], round_key: &[[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] ^= round_key[i][j];
        }
    }
}

pub fn expansion(key: &[u8; 4 * NK], w: &mut [u8; 4 * NB * (NR + 1)]) {
    let mut w_index = 0;
    for i in 0..NK * 4 {
        w[w_index] = key[i];
        w_index += 1;
    }

    while w_index < NR * 4 * NB {
        let temp = w[w_index - 4];
        if w_index % (NK * 4) == 0 {
            let mut t = _mm_loadu_si128(&temp.to_le_bytes()[0..16] as *const __m128i);
            t = _mm_shuffle_epi32(t, _MM_SHUFFLE(3, 0, 1, 2));
            t = _mm_xor_si128(t, _mm_set1_epi8(crate::aes::RCON[w_index / (NK * 4)]));
            let mut sbox_result = [0u8; 4];
            for j in 0..4 {
                let sbox_val = unsafe { core::ptr::addr_of!(crate::aes::SBOX)[t.extract(j) as usize] };
                sbox_result[j] = sbox_val;
            }
            t = _mm_loadu_si128(sbox_result.as_ptr() as *const __m128i);
            t = _mm_xor_si128(t, _mm_loadu_si128(&w[w_index - NK * 4].to_le_bytes()[0..16] as *const __m128i));
            w[w_index] = u32::from_le_bytes([t.extract(0), t.extract(1), t.extract(2), t.extract(3)] as [u8; 4]);
        } else if NK > 6 && w_index % (NK * 4) == 4 {
            let mut t = _mm_loadu_si128(&temp.to_le_bytes()[0..16] as *const __m128i);
            let mut sbox_result = [0u8; 16];
            for j in 0..16 {
                let sbox_val = unsafe { core::ptr::addr_of!(crate::aes::SBOX)[t.extract(j) as usize] };
                sbox_result[j] = sbox_val;
            }
            t = _mm_loadu_si128(sbox_result.as_ptr() as *const __m128i);
            t = _mm_xor_si128(t, _mm_loadu_si128(&w[w_index - NK * 4].to_le_bytes()[0..16] as *const __m128i));
            w[w_index] = u32::from_le_bytes([t.extract(0), t.extract(1), t.extract(2), t.extract(3)] as [u8; 4]);
        } else {
            w[w_index] = w[w_index - 4] ^ w[w_index - NK * 4];
        }
        w_index += 1;
    }
}
```

### FILE: src/matrix.rs
```rust
use crate::aes::{NB, NR};
use std::slice::from_raw_parts_mut;

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let col = [
            state[0][c],
            state[1][c],
            state[2][c],
            state[3][c],
        ];

        let res = [
            g_mult(col[0], 2),
            g_mult(col[1], 3),
            col[2],
            g_mult(col[3], 3),
        ];

        for i in 0..4 {
            temp_state[i][c] = res[i];
        }
    }

    for i in 0..4 {
        for c in 0..NB {
            state[i][c] = temp_state[i][c];
        }
    }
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

        let res = [
            g_mult(col[0], 0xE),
            g_mult(col[1], 0xB),
            g_mult(col[2], 0xD),
            g_mult(col[3], 0x9),
        ];

        for i in 0..4 {
            temp_state[i][c] = res[i];
        }
    }

    for i in 0..4 {
        for c in 0..NB {
            state[i][c] = temp_state[i][c];
        }
    }
}
```

### FILE: src/padding.rs
```rust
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
    for i in (input_len - pad_value)..input_len {
        if input[i] != pad_value {
            return input_len;
        }
    }
    input_len - pad_value as usize
}
```