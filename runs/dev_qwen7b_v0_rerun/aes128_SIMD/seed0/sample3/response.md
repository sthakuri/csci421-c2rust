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

    let mut i = 0;
    let mut j = 0;
    while i < len {
        let octet_a = i < len as usize ? input[i] as u32 : 0;
        i += 1;
        let octet_b = i < len as usize ? input[i] as u32 : 0;
        i += 1;
        let octet_c = i < len as usize ? input[i] as u32 : 0;
        i += 1;

        let triple = (octet_a << 16) | (octet_b << 8) | octet_c;

        output[j] = BASE64_TABLE.chars().nth((triple >> 18) as usize).unwrap() as u8;
        j += 1;
        output[j] = BASE64_TABLE.chars().nth((triple >> 12) as usize).unwrap() as u8;
        j += 1;
        output[j] = BASE64_TABLE.chars().nth((triple >> 6) as usize).unwrap() as u8;
        j += 1;
        output[j] = BASE64_TABLE.chars().nth(triple as usize).unwrap() as u8;
        j += 1;
    }

    for _ in 0..(3 - (len % 3)) % 3 {
        output[j -= 1] = b'=';
    }

    unsafe { str::from_utf8_unchecked(&output[..output_len]).to_string() }
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let first_vec = [first; 4];
    let second_vec = [second; 4];
    let mult_result = g_mult_sse(_mm_loadu_si128(&first_vec as *const _ as *const __m128i), _mm_loadu_si128(&second_vec as *const _ as *const __m128i));
    _mm_extract_epi8(mult_result, 0) as u8
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut result = _mm_setzero_si128();
    for i in 0..8 {
        if _mm_movemask_epi8(_mm_cmpeq_epi8(second, _mm_set1_epi8(1))) & 1 << i != 0 {
            result = _mm_or_si128(result, g_mult_sse_byte(_mm_extract_epi8(first, i) as u8, 0x01).into());
        }
        first = _mm_slli_epi16(first, 1);
        if _mm_movemask_epi8(_mm_and_si128(first, _mm_set1_epi16(0x8000))) & 1 << i != 0 {
            first = _mm_xor_si128(first, 0x1b.into());
        }
        second = _mm_srli_epi16(second, 1);
    }
    result
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let mut column = _mm_setzero_si128();
        for r in 0..4 {
            let value = _mm_set1_epi8(state[r][c] as i8);
            column = _mm_or_si128(column, g_mult_sse(value, _mm_set1_epi8(0x02)).or(g_mult_sse(value, _mm_set1_epi8(0x03))).or(value).or(g_mult_sse(value, _mm_set1_epi8(0x03))));
        }
        for r in 0..4 {
            state[r][c] = _mm_extract_epi8(column, r) as u8;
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
        state[i / 4][i % 4] = in_data[i];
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
        out[i] = state[i / 4][i % 4];
    }
}

pub fn inv_cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = array_init::array_init(|_| [0u8; NB]);
    for i in 0..4 * NB {
        state[i / 4][i % 4] = in_data[i];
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
        out[i] = state[i / 4][i % 4];
    }
}
```

### FILE: src/cipher_utils.rs

```rust
use crate::aes::{NB, NR};
pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut result = 0;
    let mut multiplier = second;
    for _ in 0..8 {
        if multiplier & 1 != 0 {
            result ^= first;
        }
        first <<= 1;
        if first & 0x100 != 0 {
            first ^= 0x1b;
        }
        multiplier >>= 1;
    }
    result
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        state[i].iter_mut().for_each(|byte| *byte = crate::base64::BASE64_TABLE.bytes().nth(*byte as usize).unwrap() as u8);
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        state[i].iter_mut().for_each(|byte| *byte = crate::base64::BASE64_TABLE.bytes().position(|b| b == *byte as u8).unwrap() as u8);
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
    let mut i = 0;
    while i < 4 * NK {
        w[i] = key[i];
        i += 1;
    }
    while i < 4 * NB * (NR + 1) {
        let temp = if i % (4 * NK) == 0 {
            let mut new_word = [0u8; 4];
            let mut t = i / (4 * NK);
            new_word[0] = g_mult(w[i - 4 * NK + 12], 0x02) ^ g_mult(w[i - 4 * NK + 5], 0x03) ^ g_mult(w[i - 4 * NK], 0x01) ^ Rcon[t];
            new_word[1] = g_mult(w[i - 4 * NK + 13], 0x02) ^ g_mult(w[i - 4 * NK + 6], 0x03) ^ g_mult(w[i - 4 * NK + 1], 0x01);
            new_word[2] = g_mult(w[i - 4 * NK + 14], 0x02) ^ g_mult(w[i - 4 * NK + 7], 0x03) ^ g_mult(w[i - 4 * NK + 2], 0x01);
            new_word[3] = g_mult(w[i - 4 * NK + 15], 0x02) ^ g_mult(w[i - 4 * NK + 8], 0x03) ^ g_mult(w[i - 4 * NK + 3], 0x01);
            new_word
        } else if NK > 6 && i % (4 * NK) == 4 {
            let mut new_word = [0u8; 4];
            new_word[0] = g_mult(w[i - 4 * NK + 3], 0x02) ^ g_mult(w[i - 4 * NK + 0], 0x03) ^ g_mult(w[i - 4 * NK + 1], 0x01) ^ g_mult(w[i - 4 * NK + 2], 0x01);
            new_word[1] = g_mult(w[i - 4 * NK + 7], 0x02) ^ g_mult(w[i - 4 * NK + 4], 0x03) ^ g_mult(w[i - 4 * NK + 5], 0x01) ^ g_mult(w[i - 4 * NK + 6], 0x01);
            new_word[2] = g_mult(w[i - 4 * NK + 11], 0x02) ^ g_mult(w[i - 4 * NK + 8], 0x03) ^ g_mult(w[i - 4 * NK + 9], 0x01) ^ g_mult(w[i - 4 * NK + 10], 0x01);
            new_word[3] = g_mult(w[i - 4 * NK + 15], 0x02) ^ g_mult(w[i - 4 * NK + 12], 0x03) ^ g_mult(w[i - 4 * NK + 13], 0x01) ^ g_mult(w[i - 4 * NK + 14], 0x01);
            new_word
        } else {
            let mut new_word = [0u8; 4];
            new_word[0] = g_mult(w[i - 4 * NK + 3], 0x02) ^ g_mult(w[i - 4 * NK + 0], 0x03) ^ w[i - 4 * NK + 1];
            new_word[1] = g_mult(w[i - 4 * NK + 7], 0x02) ^ g_mult(w[i - 4 * NK + 4], 0x03) ^ w[i - 4 * NK + 5];
            new_word[2] = g_mult(w[i - 4 * NK + 11], 0x02) ^ g_mult(w[i - 4 * NK + 8], 0x03) ^ w[i - 4 * NK + 9];
            new_word[3] = g_mult(w[i - 4 * NK + 15], 0x02) ^ g_mult(w[i - 4 * NK + 12], 0x03) ^ w[i - 4 * NK + 13];
            new_word
        };
        w[i] = new_word[0];
        w[i + 1] = new_word[1];
        w[i + 2] = new_word[2];
        w[i + 3] = new_word[3];
        i += 4;
    }
}
```

### FILE: src/matrix.rs

```rust
use crate::aes::{NB, NR};
pub fn columns(state: &mut [[u8; NB]; 4]) {
    for c in 0..NB {
        let mut temp = [0u8; NB];
        for r in 0..4 {
            temp[r] = g_mult(0x02, state[0][c]) ^ g_mult(0x03, state[1][c]) ^ state[2][c] ^ state[3][c];
        }
        state[c].copy_from_slice(&temp);
    }
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    for c in 0..NB {
        let mut temp = [0u8; NB];
        for r in 0..4 {
            temp[r] = g_mult(0x0e, state[0][c]) ^ g_mult(0x0b, state[1][c]) ^ g_mult(0x0d, state[2][c]) ^ g_mult(0x09, state[3][c]);
        }
        state[c].copy_from_slice(&temp);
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
    output[padded_len - pad_value..padded_len].fill(pad_value as u8);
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