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
use std::ffi::CString;
use std::os::raw::c_char;

const BASE64_TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn encode_block(triple: u32) -> [u8; 4] {
    [
        BASE64_TABLE[(triple >> 18) as usize],
        BASE64_TABLE[(triple >> 12) as usize],
        BASE64_TABLE[(triple >> 6) as usize],
        BASE64_TABLE[triple as usize],
    ]
}

fn encode_trailing_octets(octet_a: u8, octet_b: Option<u8>) -> [u8; 4] {
    match octet_b {
        Some(octet_b) => {
            let triple = ((octet_a as u32) << 16) | ((octet_b as u32) << 8);
            encode_block(triple)
        }
        None => {
            let triple = ((octet_a as u32) << 16);
            encode_block(triple).into_iter().take(2).chain([b'=', b'=']).collect::<Vec<_>>()[..4]
                .try_into()
                .unwrap()
        }
    }
}

impl From<u8> for char {
    fn from(byte: u8) -> Self {
        unsafe { *BASE64_TABLE.get_unchecked(byte as usize) as char }
    }
}

pub fn base64_encode(input: &[u8], len: usize) -> String {
    let mut output = String::with_capacity((4 * (len + 2) / 3) + 1);
    let mut i = 0;

    while i < len {
        let octet_a = if i < len { input[i] } else { 0 };
        i += 1;
        let octet_b = if i < len { Some(input[i]) } else { None };
        i += 1;
        let octet_c = if i < len { Some(input[i]) } else { None };
        i += 1;

        let triple = (octet_a as u32) << 16 | (octet_b.map_or(0, |b| b as u32) << 8) | (octet_c.map_or(0, |c| c as u32));

        output.push(char::from(BASE64_TABLE[(triple >> 18) as usize]));
        output.push(char::from(BASE64_TABLE[(triple >> 12) as usize]));
        output.push(char::from(BASE64_TABLE[(triple >> 6) as usize]));
        output.push(char::from(BASE64_TABLE[triple as usize]));
    }

    for _ in 0..(3 - (len % 3)) % 3 {
        output.push('=');
    }

    output
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let mut result = 0;
    let mut carry = 0;
    let mut mask = 0x01;

    for _ in 0..8 {
        if second & 1 != 0 {
            result ^= first ^ carry;
        }

        carry = if first & 0x80 != 0 { 0x1b } else { 0 };

        first <<= 1;
        second >>= 1;
    }

    result
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut result = _mm_setzero_si128();
    let mut carry = _mm_setzero_si128();

    for _ in 0..8 {
        let current_bit = _mm_and_si128(second, _mm_set1_epi8(1));
        let temp = _mm_xor_si128(result, _mm_and_si128(first, current_bit));
        result = temp;
        carry = _mm_add_epi8(carry, _mm_and_si128(_mm_slli_epi16(first, 8), current_bit));

        first = _mm_slli_epi16(first, 1);
        second = _mm_srli_epi16(second, 1);
    }

    result = _mm_add_epi8(result, carry);
    result
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut col0 = _mm_setzero_si128();
    let mut col1 = _mm_setzero_si128();
    let mut col2 = _mm_setzero_si128();
    let mut col3 = _mm_setzero_si128();

    for i in 0..4 {
        col0 = _mm_xor_si128(col0, _mm_slli_epi16(_mm_set1_epi8(state[i][0]), (3 - i) * 8));
        col1 = _mm_xor_si128(col1, _mm_slli_epi16(_mm_set1_epi8(state[i][1]), (3 - i) * 8));
        col2 = _mm_xor_si128(col2, _mm_slli_epi16(_mm_set1_epi8(state[i][2]), (3 - i) * 8));
        col3 = _mm_xor_si128(col3, _mm_slli_epi16(_mm_set1_epi8(state[i][3]), (3 - i) * 8));
    }

    state[0].iter_mut().zip(col0.iter()).for_each(|(out, val)| *out = *val as u8);
    state[1].iter_mut().zip(col1.iter()).for_each(|(out, val)| *out = *val as u8);
    state[2].iter_mut().zip(col2.iter()).for_each(|(out, val)| *out = *val as u8);
    state[3].iter_mut().zip(col3.iter()).for_each(|(out, val)| *out = *val as u8);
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
    let mut state = [[0u8; NB]; 4];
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
use std::arch::x86_64::__m128i;

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut result = 0;
    let mut carry = 0;
    let mut mask = 0x01;

    for _ in 0..8 {
        if second & 1 != 0 {
            result ^= first ^ carry;
        }

        carry = if first & 0x80 != 0 { 0x1b } else { 0 };

        first <<= 1;
        second >>= 1;
    }

    result
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] = crate::base64::g_mult_sse_byte(state[i][j], crate::aes::sbox[state[i][j] as usize]);
        }
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] = crate::base64::g_mult_sse_byte(state[i][j], crate::aes::rsbox[state[i][j] as usize]);
        }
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
    let mut j = 0;
    let mut temp = [0u8; 16];

    while j < 4 * NK {
        temp[j] = key[j];
        j += 1;
    }

    while j < 4 * NB * (NR + 1) {
        temp[j] = temp[j - 1] ^ temp[j - 4] ^ crate::cipher_utils::g_mult(temp[j - 4], crate::aes::Rcon[j / 4 - 1]);
        j += 1;
    }

    for j in 0..4 * NK {
        w[i] = temp[j];
        i += 1;
    }

    while i < 4 * NB * (NR + 1) {
        temp[j] = temp[j - 1] ^ temp[j - 4];
        w[i] = temp[j];
        i += 1;
        j += 1;
    }
}
```

### FILE: src/matrix.rs

```rust
use crate::aes::{NB, NR};

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let temp_state = [
        state[0][0] ^ crate::cipher_utils::g_mult(state[1][0], 0x02) ^ crate::cipher_utils::g_mult(state[2][0], 0x03) ^ state[3][0],
        state[0][1] ^ state[1][1] ^ crate::cipher_utils::g_mult(state[2][1], 0x02) ^ crate::cipher_utils::g_mult(state[3][1], 0x03),
        state[0][2] ^ state[1][2] ^ state[2][2] ^ crate::cipher_utils::g_mult(state[3][2], 0x02) ^ crate::cipher_utils::g_mult(state[3][2], 0x03),
        state[0][3] ^ crate::cipher_utils::g_mult(state[1][3], 0x02) ^ state[2][3] ^ state[3][3] ^ crate::cipher_utils::g_mult(state[3][3], 0x02),
    ];

    for c in 0..NB {
        state[0][c] = temp_state[c];
    }
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let temp_state = [
        state[0][0] ^ crate::cipher_utils::g_mult(state[1][0], 0x0e) ^ crate::cipher_utils::g_mult(state[2][0], 0x0b) ^ crate::cipher_utils::g_mult(state[3][0], 0x0d),
        state[0][1] ^ crate::cipher_utils::g_mult(state[1][1], 0x09) ^ crate::cipher_utils::g_mult(state[2][1], 0x0e) ^ crate::cipher_utils::g_mult(state[3][1], 0x0b),
        state[0][2] ^ crate::cipher_utils::g_mult(state[1][2], 0x0d) ^ crate::cipher_utils::g_mult(state[2][2], 0x09) ^ crate::cipher_utils::g_mult(state[3][2], 0x0e),
        state[0][3] ^ crate::cipher_utils::g_mult(state[1][3], 0x0b) ^ crate::cipher_utils::g_mult(state[2][3], 0x0d) ^ crate::cipher_utils::g_mult(state[3][3], 0x09),
    ];

    for c in 0..NB {
        state[0][c] = temp_state[c];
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
    output[input_len..].fill(pad_value as u8);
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
        if input[i] as usize != pad_value {
            return input_len;
        }
    }

    input_len - pad_value
}
```