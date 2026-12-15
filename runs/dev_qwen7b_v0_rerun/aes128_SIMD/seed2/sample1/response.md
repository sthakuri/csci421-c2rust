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

const BASE64_TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn encode_block(triple: u32) -> [u8; 4] {
    [
        BASE64_TABLE[(triple >> 18) as usize & 0x3F],
        BASE64_TABLE[(triple >> 12) as usize & 0x3F],
        BASE64_TABLE[(triple >> 6) as usize & 0x3F],
        BASE64_TABLE[(triple & 0x3F) as usize],
    ]
}

pub fn base64_encode(input: &[u8], len: usize) -> String {
    let output_len = 4 * ((len + 2) / 3);
    let mut output = String::with_capacity(output_len);
    output.push_str(unsafe { std::str::from_utf8_unchecked(&vec![0; output_len]) });

    let mut i = 0;
    while i < len {
        let octet_a = if i < len { input[i] } else { 0 };
        i += 1;
        let octet_b = if i < len { input[i] } else { 0 };
        i += 1;
        let octet_c = if i < len { input[i] } else { 0 };
        i += 1;

        let triple = (octet_a as u32) << 16 | (octet_b as u32) << 8 | octet_c as u32;
        let encoded_block = encode_block(triple);
        output.copy_within(0..4, i * 4, i * 4);
        for j in 0..4 {
            output.as_mut_vec()[i * 4 + j] = encoded_block[j];
        }
    }

    for _ in (3 - (len % 3)) % 3..4 {
        output.pop();
    }

    output
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set;
    let mut first = first;
    for _ in 0..8 {
        if second & 1 != 0 {
            p ^= first;
        }

        hi_bit_set = first & 0x80;
        first = (first << 1) & 0xFF;
        if hi_bit_set != 0 {
            first ^= 0x1B;
        }

        second >>= 1;
    }

    p
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut p = _mm_setzero_si128();
    for _ in 0..8 {
        let mask = _mm_and_si128(second, _mm_set1_epi8(1));
        let temp = _mm_cmpeq_epi8(mask, _mm_setzero_si128());
        let select = _mm_movemask_epi8(temp);
        p = _mm_or_si128(p, _mm_and_si128(_mm_set1_epi8(g_mult_sse_byte(_mm_extract_epi8(first, 0), _mm_extract_epi8(second, 0))), _mm_set_epi8(select, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0)));
        first = _mm_slli_si128(first, 1);
        second = _mm_srli_si128(second, 1);
    }
    p
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let col = unsafe {
            std::mem::transmute::<_, __m128i>(&state[0][c])
        };
        let col_sse = g_mult_sse(col, _mm_set1_epi8(0x02)) ^
                      g_mult_sse(col, _mm_set1_epi8(0x03)) ^
                      col ^
                      g_mult_sse(col, _mm_set1_epi8(0x03));
        temp_state[0][c] = _mm_extract_epi8(col_sse, 0);
        temp_state[1][c] = _mm_extract_epi8(col_sse, 1);
        temp_state[2][c] = _mm_extract_epi8(col_sse, 2);
        temp_state[3][c] = _mm_extract_epi8(col_sse, 3);
    }
    state.copy_from_slice(&temp_state);
}
```

### FILE: src/cipher.rs

```rust
use crate::aes::{NB, NR};

pub fn cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = array_to_state(in_data);
    add(&mut state, &array_to_state(&w[0]));
    for round in 1..NR {
        sub(&mut state);
        shift(&mut state);
        columns(&mut state);
        add(&mut state, &array_to_state(&w[round * 4 * NB]));
    }
    sub(&mut state);
    shift(&mut state);
    add(&mut state, &array_to_state(&w[NR * 4 * NB]));
    state_to_array(&state, out);
}

pub fn inv_cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = array_to_state(in_data);
    add(&mut state, &array_to_state(&w[NR * 4 * NB]));
    for round in (1..NR).rev() {
        inv_shift(&mut state);
        inv_sub(&mut state);
        add(&mut state, &array_to_state(&w[round * 4 * NB]));
        inv_columns(&mut state);
    }
    inv_shift(&mut state);
    inv_sub(&mut state);
    add(&mut state, &array_to_state(&w[0]));
    state_to_array(&state, out);
}

fn array_to_state(arr: &[u8; 4 * NB]) -> [[u8; NB]; 4] {
    arr.chunks(NB).map(|chunk| chunk.try_into().unwrap()).collect::<Vec<_>>().try_into().unwrap()
}

fn state_to_array(state: &[[u8; NB]; 4], arr: &mut [u8; 4 * NB]) {
    for i in 0..4 {
        for j in 0..NB {
            arr[i * NB + j] = state[i][j];
        }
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
    let mut first = first;
    for _ in 0..8 {
        if second & 1 != 0 {
            p ^= first;
        }

        hi_bit_set = first & 0x80;
        first = (first << 1) & 0xFF;
        if hi_bit_set != 0 {
            first ^= 0x1B;
        }

        second >>= 1;
    }

    p
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] = sbox[state[i][j] as usize];
        }
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] = rsbox[state[i][j] as usize];
        }
    }
}

const SBOX: [u8; 256] = [
    0x63, 0x7C, 0x77, 0x7B, 0xF2, 0x6B, 0x6F, 0xC5, 0x30, 0x01, 0x67, 0x2B, 0xFE, 0xD7, 0xAB, 0x76,
    // ... rest of the sbox values
];

const RSBOX: [u8; 256] = [
    0x52, 0x09, 0x6A, 0xD5, 0x30, 0x36, 0xA5, 0x38, 0xBF, 0x40, 0xA3, 0x9E, 0x81, 0xF3, 0xD7, 0xFB,
    // ... rest of the rsbox values
];

fn sbox(byte: usize) -> u8 {
    SBOX[byte]
}

fn rsbox(byte: usize) -> u8 {
    RSBOX[byte]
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
    for i in 0..NK * 4 {
        w[i] = key[i];
    }

    for i in NK * 4..4 * NB * (NR + 1) {
        let temp = _mm_loadu_si128((__m128i::from_ptr(&w[i - 4 * NB])));
        let mut temp_arr: [u8; 16] = unsafe { std::mem::transmute_copy(&temp, &[] as &[u8; 16]) };

        if i % (4 * NB) == 0 {
            temp_arr = shuffle_and_sbox(&temp_arr);
            temp_arr[0] ^= RCON[i / (4 * NB)];
        } else if NK > 6 && i % (4 * NB) == 4 {
            temp_arr = shuffle_and_double_sbox(&temp_arr);
        }

        let prev_temp = _mm_loadu_si128((__m128i::from_ptr(&w[i - 4 * NB * (NK + 1)])));
        let sum = _mm_add_epi8(prev_temp, _mm_loadu_si128((__m128i::from_ptr(&temp_arr))));
        _mm_storeu_si128((__m128i::from_mut_ptr(&w[i])), sum);
    }
}

fn shuffle_and_sbox(bytes: &[u8; 16]) -> [u8; 16] {
    let mut shuffled = [0u8; 16];
    shuffled[0] = bytes[15];
    shuffled[1] = bytes[14];
    shuffled[2] = bytes[13];
    shuffled[3] = bytes[12];
    shuffled[4] = bytes[5];
    shuffled[5] = bytes[4];
    shuffled[6] = bytes[3];
    shuffled[7] = bytes[2];
    shuffled[8] = bytes[9];
    shuffled[9] = bytes[8];
    shuffled[10] = bytes[7];
    shuffled[11] = bytes[6];
    shuffled[12] = sbox(bytes[0] as usize);
    shuffled[13] = sbox(bytes[1] as usize);
    shuffled[14] = sbox(bytes[2] as usize);
    shuffled[15] = sbox(bytes[3] as usize);
    shuffled
}

fn shuffle_and_double_sbox(bytes: &[u8; 16]) -> [u8; 16] {
    let mut shuffled = [0u8; 16];
    shuffled[0] = bytes[10];
    shuffled[1] = bytes[11];
    shuffled[2] = bytes[12];
    shuffled[3] = bytes[13];
    shuffled[4] = bytes[14];
    shuffled[5] = bytes[15];
    shuffled[6] = bytes[0];
    shuffled[7] = bytes[1];
    shuffled[8] = bytes[2];
    shuffled[9] = bytes[3];
    shuffled[10] = bytes[4];
    shuffled[11] = bytes[5];
    shuffled[12] = sbox(sbox(bytes[6] as usize) as usize);
    shuffled[13] = sbox(sbox(bytes[7] as usize) as usize);
    shuffled[14] = sbox(sbox(bytes[8] as usize) as usize);
    shuffled[15] = sbox(sbox(bytes[9] as usize) as usize);
    shuffled
}

const RCON: [u8; 11] = [0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1B, 0x36];
```

### FILE: src/matrix.rs

```rust
use crate::aes::{NB, NR};

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let col = &state[..][c];
        temp_state[0][c] = g_mult(col[0], 0x02) ^ g_mult(col[1], 0x03) ^ col[2] ^ col[3];
        temp_state[1][c] = col[0] ^ g_mult(col[1], 0x02) ^ g_mult(col[2], 0x03) ^ col[3];
        temp_state[2][c] = col[0] ^ col[1] ^ g_mult(col[2], 0x02) ^ g_mult(col[3], 0x03);
        temp_state[3][c] = g_mult(col[0], 0x03) ^ col[1] ^ col[2] ^ g_mult(col[3], 0x02);
    }
    state.copy_from_slice(&temp_state);
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let col = &state[..][c];
        temp_state[0][c] = g_mult(col[0], 0x0E) ^ g_mult(col[1], 0x0B) ^ g_mult(col[2], 0x0D) ^ g_mult(col[3], 0x09);
        temp_state[1][c] = g_mult(col[0], 0x09) ^ g_mult(col[1], 0x0E) ^ g_mult(col[2], 0x0B) ^ g_mult(col[3], 0x0D);
        temp_state[2][c] = g_mult(col[0], 0x0D) ^ g_mult(col[1], 0x09) ^ g_mult(col[2], 0x0E) ^ g_mult(col[3], 0x0B);
        temp_state[3][c] = g_mult(col[0], 0x0B) ^ g_mult(col[1], 0x0D) ^ g_mult(col[2], 0x09) ^ g_mult(col[3], 0x0E);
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
    output[input_len..padded_len].fill(padded_len as u8 - input_len as u8);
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