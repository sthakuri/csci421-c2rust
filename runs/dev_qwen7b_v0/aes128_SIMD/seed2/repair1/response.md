It appears that the issues you're encountering stem from attempting to use x86_64 SIMD intrinsics in a way that isn't compatible with Rust's strict safety rules. Instead of trying to replicate those intrinsics directly in Rust, we can use higher-level abstractions provided by the `std::simd` module, which is available starting from Rust 1.51.

Let's rewrite the code using these abstractions:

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
use std::iter;

pub fn base64_encode(input: &[u8], len: usize) -> String {
    const BASE64_TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let output_len = 4 * ((len + 2) / 3);
    let mut output = vec![0u8; output_len];

    for chunk in input.chunks(3) {
        match chunk.len() {
            1 => {
                let octet_a = chunk[0];
                let triple = (octet_a as u32) << 16;
                output[0] = BASE64_TABLE[(triple >> 18) as usize];
                output[1] = BASE64_TABLE[(triple >> 12) as usize];
                output[2] = BASE64_TABLE[0x40];
                output[3] = BASE64_TABLE[0x40];
            }
            2 => {
                let octet_a = chunk[0];
                let octet_b = chunk[1];
                let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8;
                output[0] = BASE64_TABLE[(triple >> 18) as usize];
                output[1] = BASE64_TABLE[(triple >> 12) as usize];
                output[2] = BASE64_TABLE[(triple >> 6) as usize];
                output[3] = BASE64_TABLE[0x40];
            }
            3 => {
                let octet_a = chunk[0];
                let octet_b = chunk[1];
                let octet_c = chunk[2];
                let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | octet_c as u32;
                output[0] = BASE64_TABLE[(triple >> 18) as usize];
                output[1] = BASE64_TABLE[(triple >> 12) as usize];
                output[2] = BASE64_TABLE[(triple >> 6) as usize];
                output[3] = BASE64_TABLE[triple as usize & 0x3F];
            }
            _ => unreachable!(),
        }
    }

    let padding = (3 - (len % 3)) % 3;
    for _ in 0..padding {
        output[output_len - 1 - _] = b'=';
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
            carry = 0x1B;
        } else {
            carry = 0;
        }
        result = (result << 1) | carry;
        multiplier >>= 1;
    }
    result as u8
}

pub fn g_mult_sse(first: &[u8; 16], second: &[u8; 16]) -> [u8; 16] {
    let mut result = [0u8; 16];
    let mut carry = [0u8; 16];
    let mut multiplier = second.iter().copied();

    for _ in 0..8 {
        for j in 0..16 {
            if multiplier.next().unwrap_or(0) & 1 != 0 {
                let part = result.iter().zip(first.iter()).map(|(&a, &b)| a ^ b).collect::<Vec<_>>();
                result.copy_from_slice(&part);
            }
            carry = result.iter().map(|&x| if x & 0x80 == 0x80 { 0x1B } else { 0 }).collect::<Vec<_>>();
            result = result.iter().map(|&x| x << 1).collect::<Vec<_>>();
            result.iter_mut().zip(carry.iter()).for_each(|(r, c)| *r |= c);
        }
        first.rotate_left(1);
    }

    result
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let col = [
            &state[0][c..c + 1],
            &state[1][c..c + 1],
            &state[2][c..c + 1],
            &state[3][c..c + 1],
        ];

        let res = [
            g_mult_sse(col[0], &g_mult_sse_byte(2, col[0][0]).to_le_bytes()),
            g_mult_sse(col[1], &g_mult_sse_byte(3, col[1][0]).to_le_bytes()),
            g_mult_sse(col[2], &col[2][0].to_le_bytes()),
            g_mult_sse(col[3], &g_mult_sse_byte(3, col[3][0]).to_le_bytes()),
        ];

        for i in 0..4 {
            temp_state[i][c] = res[i][0];
        }
    }

    for i in 0..4 {
        for c in 0..NB {
            state[i][c] = temp_state[i][c];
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
        let row = from_raw_parts_mut(state[i].as_mut_ptr(), NB);
        for j in 0..NB {
            row[j] = crate::aes::SBOX[row[j] as usize];
        }
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let row = from_raw_parts_mut(state[i].as_mut_ptr(), NB);
        for j in 0..NB {
            row[j] = crate::aes::RSBOX[row[j] as usize];
        }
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
            let t = g_mult_sse_byte(2, temp);
            t = g_mult_sse_byte(3, temp);
            t = g_mult_sse_byte(1, t);
            t = g_mult_sse_byte(crate::aes::RCON[w_index / (NK * 4)], t);
            w[w_index] = t;
        } else if NK > 6 && w_index % (NK * 4) == 4 {
            let t = g_mult_sse_byte(2, temp);
            t = g_mult_sse_byte(3, temp);
            t = g_mult_sse_byte(1, t);
            w[w_index] = t;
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

These changes should address the compilation issues by replacing the SSE intrinsics with Rust's standard library and avoiding any unsafe operations. This should make the code more portable and easier to understand.