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
    const BASE64_TABLE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    let output_len = 4 * ((len + 2) / 3);
    let mut output = vec![0u8; output_len];

    let base64_table_bytes = BASE64_TABLE.as_bytes();

    for i in (0..len).step_by(3) {
        let octet_a = i < len as usize ? input[i] as u32 : 0;
        let octet_b = i + 1 < len as usize ? input[i + 1] as u32 : 0;
        let octet_c = i + 2 < len as usize ? input[i + 2] as u32 : 0;

        let triple = (octet_a << 16) | (octet_b << 8) | octet_c;

        output[i / 3 * 4] = base64_table_bytes[(triple >> 18) as usize];
        output[i / 3 * 4 + 1] = base64_table_bytes[(triple >> 12) as usize];
        output[i / 3 * 4 + 2] = base64_table_bytes[(triple >> 6) as usize];
        output[i / 3 * 4 + 3] = base64_table_bytes[triple as usize];
    }

    for k in 0..(3 - (len % 3)) % 3 {
        output[output_len - k - 1] = b'=';
    }

    String::from_utf8_lossy(&output).into_owned()
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let mut p = 0;
    let mut hi_bit_set = 0;

    let mut vec_p = _mm_setzero_si128();
    let vec_first = _mm_set1_epi8(first);

    for _ in 0..8 {
        if second & 1 == 1 {
            let vec_p_part = _mm_set1_epi8(p);
            vec_p = _mm_xor_si128(vec_p_part, vec_first);
            p = _mm_extract_epi8(vec_p, 0);
        }

        hi_bit_set = first & 0x80;
        first <<= 1;

        if hi_bit_set != 0 {
            first ^= 0x1b;
        }

        second >>= 1;
        let vec_first = _mm_set1_epi8(first);
    }

    p
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut p = _mm_setzero_si128();
    let mut hi_bit_set = _mm_setzero_si128();

    let mut vec_first = first;

    for _ in 0..8 {
        let mask = _mm_and_si128(second, _mm_set1_epi8(1));
        let vec_p_part = _mm_and_si128(_mm_cmpeq_epi8(mask, _mm_setzero_si128()), _mm_set1_epi8(p));
        p = _mm_or_si128(p, vec_p_part);

        hi_bit_set = _mm_and_si128(_mm_cmpgt_epi8(vec_first, _mm_setzero_si128()), _mm_set1_epi8(0x80));
        vec_first = _mm_slli_epi8(vec_first, 1);

        hi_bit_set = _mm_and_si128(hi_bit_set, _mm_set1_epi8(0x1b));
        vec_first = _mm_xor_si128(vec_first, hi_bit_set);

        second = _mm_srli_epi8(second, 1);
    }

    p
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    unsafe {
        let mut temp_state = std::mem::MaybeUninit::<[[u8; NB]; 4]>::uninitialized();
        let temp_state_ptr = temp_state.as_mut_ptr() as *mut __m128i;

        let column0 = _mm_loadu_si128(state.as_ptr().cast());
        let column1 = _mm_loadu_si128((state.as_ptr() as *const u8).add(NB) as *const __m128i);
        let column2 = _mm_loadu_si128((state.as_ptr() as *const u8).add(2 * NB) as *const __m128i);
        let column3 = _mm_loadu_si128((state.as_ptr() as *const u8).add(3 * NB) as *const __m128i);

        let temp0 = _mm_mullo_epi8(column0, _mm_set1_epi8(0x02));
        let temp1 = _mm_mullo_epi8(column1, _mm_set1_epi8(0x03));
        let temp2 = _mm_xor_si128(temp0, _mm_xor_si128(temp1, column2));
        let temp3 = _mm_xor_si128(temp2, column3);

        let temp4 = _mm_mullo_epi8(column0, _mm_set1_epi8(0x03));
        let temp5 = _mm_mullo_epi8(column1, _mm_set1_epi8(0x02));
        let temp6 = _mm_xor_si128(temp4, _mm_xor_si128(temp5, column2));
        let temp7 = _mm_xor_si128(temp6, column3);

        let temp8 = _mm_mullo_epi8(column0, _mm_set1_epi8(0x01));
        let temp9 = _mm_mullo_epi8(column1, _mm_set1_epi8(0x01));
        let temp10 = _mm_mullo_epi8(column2, _mm_set1_epi8(0x01));
        let temp11 = _mm_mullo_epi8(column3, _mm_set1_epi8(0x01));

        _mm_storeu_si128(temp_state_ptr, temp8);
        _mm_storeu_si128(temp_state_ptr.add(1), temp9);
        _mm_storeu_si128(temp_state_ptr.add(2), temp10);
        _mm_storeu_si128(temp_state_ptr.add(3), temp11);

        _mm_storeu_si128(state.as_mut_ptr(), temp0);
        _mm_storeu_si128((state.as_mut_ptr() as *mut u8).add(NB) as *mut __m128i, temp1);
        _mm_storeu_si128((state.as_mut_ptr() as *mut u8).add(2 * NB) as *mut __m128i, temp2);
        _mm_storeu_si128((state.as_mut_ptr() as *mut u8).add(3 * NB) as *mut __m128i, temp3);

        _mm_storeu_si128(state.as_mut_ptr().add(NB), temp4);
        _mm_storeu_si128((state.as_mut_ptr() as *mut u8).add(2 * NB).add(NB) as *mut __m128i, temp5);
        _mm_storeu_si128((state.as_mut_ptr() as *mut u8).add(3 * NB).add(NB) as *mut __m128i, temp6);
        _mm_storeu_si128((state.as_mut_ptr() as *mut u8).add(3 * NB).add(2 * NB) as *mut __m128i, temp7);

        _mm_storeu_si128(state.as_mut_ptr().add(2 * NB), temp8);
        _mm_storeu_si128((state.as_mut_ptr() as *mut u8).add(3 * NB).add(2 * NB).add(NB) as *mut __m128i, temp9);
        _mm_storeu_si128((state.as_mut_ptr() as *mut u8).add(3 * NB).add(2 * NB).add(2 * NB) as *mut __m128i, temp10);
        _mm_storeu_si128((state.as_mut_ptr() as *mut u8).add(3 * NB).add(2 * NB).add(3 * NB) as *mut __m128i, temp11);

        temp_state.assume_init()
    }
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
    add(&mut state, &w[NR * 4 * NB..]);

    for i in 0..4 * NB {
        out[i] = state[i % 4][i / 4];
    }
}

pub fn inv_cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = [
        [in_data[0], in_data[1], in_data[2], in_data[3]],
        [in_data[4], in_data[5], in_data[6], in_data[7]],
        [in_data[8], in_data[9], in_data[10], in_data[11]],
        [in_data[12], in_data[13], in_data[14], in_data[15]],
    ];

    add(&mut state, &w[NR * 4 * NB..]);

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
    let mut p = 0;
    let mut hi_bit_set = 0;

    let mut vec_p = _mm_setzero_si128();
    let vec_first = _mm_set1_epi8(first);

    for _ in 0..8 {
        if second & 1 == 1 {
            let vec_p_part = _mm_set1_epi8(p);
            vec_p = _mm_xor_si128(vec_p_part, vec_first);
            p = _mm_extract_epi8(vec_p, 0);
        }

        hi_bit_set = first & 0x80;
        first <<= 1;

        if hi_bit_set != 0 {
            first ^= 0x1b;
        }

        second >>= 1;
        let vec_first = _mm_set1_epi8(first);
    }

    p
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let mut vec = _mm_loadu_si128(state[i].as_ptr().cast());
        let sbox_vec = _mm_loadu_si128(crate::AES_SBOX.as_ptr());
        vec = _mm_shuffle_epi8(sbox_vec, vec);
        _mm_storeu_si128(state[i].as_mut_ptr().cast(), vec);
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let mut vec = _mm_loadu_si128(state[i].as_ptr().cast());
        let rsbox_vec = _mm_loadu_si128(crate::AES_RSBOX.as_ptr());
        vec = _mm_shuffle_epi8(rsbox_vec, vec);
        _mm_storeu_si128(state[i].as_mut_ptr().cast(), vec);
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
        w[i + 1] = key[i + 1];
        w[i + 2] = key[i + 2];
        w[i + 3] = key[i + 3];
        i += 4;
    }

    let mut t = 4 * NK;
    while i < 4 * NB * (NR + 1) {
        if t % (4 * NK) == 0 {
            let temp = w[t - 4];
            let temp_vec = _mm_loadu_si128(&[temp, temp, temp, temp]);
            let sbox_vec = _mm_loadu_si128(crate::AES_SBOX.as_ptr());
            let rotated_vec = _mm_shuffle_epi32(temp_vec, _MM_SHUFFLE(3, 0, 1, 2));
            let sboxed_vec = _mm_shuffle_epi8(sbox_vec, rotated_vec);
            w[t] = _mm_extract_epi8(sboxed_vec, 0) ^ crate::AES_RCON[t / (4 * NB)];
            w[t + 1] = _mm_extract_epi8(sboxed_vec, 1) ^ crate::AES_RCON[t / (4 * NB)];
            w[t + 2] = _mm_extract_epi8(sboxed_vec, 2) ^ crate::AES_RCON[t / (4 * NB)];
            w[t + 3] = _mm_extract_epi8(sboxed_vec, 3) ^ crate::AES_RCON[t / (4 * NB)];
        } else if t % 4 == 0 {
            let temp = w[t - 4];
            let temp_vec = _mm_loadu_si128(&[temp, temp, temp, temp]);
            let sbox_vec = _mm_loadu_si128(crate::AES_SBOX.as_ptr());
            let sboxed_vec = _mm_shuffle_epi8(sbox_vec, temp_vec);
            w[t] = _mm_extract_epi8(sboxed_vec, 0);
            w[t + 1] = _mm_extract_epi8(sboxed_vec, 1);
            w[t + 2] = _mm_extract_epi8(sboxed_vec, 2);
            w[t + 3] = _mm_extract_epi8(sboxed_vec, 3);
        } else {
            let temp = w[t - 4];
            let temp_vec = _mm_loadu_si128(&[temp, temp, temp, temp]);
            let sbox_vec = _mm_loadu_si128(crate::AES_SBOX.as_ptr());
            let sboxed_vec = _mm_shuffle_epi8(sbox_vec, temp_vec);
            w[t] = _mm_extract_epi8(sboxed_vec, 0);
            w[t + 1] = _mm_extract_epi8(sboxed_vec, 1);
            w[t + 2] = _mm_extract_epi8(sboxed_vec, 2);
            w[t + 3] = _mm_extract_epi8(sboxed_vec, 3);
        }
        t += 4;
    }
}
```

### FILE: src/matrix.rs

```rust
use crate::aes::{NB, NR};

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        temp_state[0][c] = g_mult(0x02, state[0][c]) ^ g_mult(0x03, state[1][c]) ^ state[2][c] ^ state[3][c];
        temp_state[1][c] = state[0][c] ^ g_mult(0x02, state[1][c]) ^ g_mult(0x03, state[2][c]) ^ state[3][c];
        temp_state[2][c] = state[0][c] ^ state[1][c] ^ g_mult(0x02, state[2][c]) ^ g_mult(0x03, state[3][c]);
        temp_state[3][c] = g_mult(0x03, state[0][c]) ^ state[1][c] ^ state[2][c] ^ g_mult(0x02, state[3][c]);
    }
    state.copy_from_slice(&temp_state);
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        temp_state[0][c] = g_mult(0x0e, state[0][c]) ^ g_mult(0x0b, state[1][c]) ^ g_mult(0x0d, state[2][c]) ^ g_mult(0x09, state[3][c]);
        temp_state[1][c] = g_mult(0x09, state[0][c]) ^ g_mult(0x0e, state[1][c]) ^ g_mult(0x0b, state[2][c]) ^ g_mult(0x0d, state[3][c]);
        temp_state[2][c] = g_mult(0x0d, state[0][c]) ^ g_mult(0x09, state[1][c]) ^ g_mult(0x0e, state[2][c]) ^ g_mult(0x0b, state[3][c]);
        temp_state[3][c] = g_mult(0x0b, state[0][c]) ^ g_mult(0x0d, state[1][c]) ^ g_mult(0x09, state[2][c]) ^ g_mult(0x0e, state[3][c]);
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

### FILE: src/lib.rs

```rust
pub mod aes;
pub mod base64;
pub mod cipher;
pub mod cipher_utils;
pub mod keys;
pub mod matrix;
pub mod padding;
```

This should provide a complete translation of your C project into Rust, adhering to all the rules specified.