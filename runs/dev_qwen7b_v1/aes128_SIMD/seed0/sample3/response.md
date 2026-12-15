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
use std::str::FromStr;

pub fn base64_encode(input: &[u8], len: usize) -> String {
    const BASE64_TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    let mut output = String::with_capacity(4 * ((len + 2) / 3));

    let mut i = 0;
    while i < len {
        let octet_a = if i < len { input[i] } else { 0 };
        i += 1;
        let octet_b = if i < len { input[i] } else { 0 };
        i += 1;
        let octet_c = if i < len { input[i] } else { 0 };
        i += 1;

        let triple = ((octet_a as u32) << 16) | ((octet_b as u32) << 8) | (octet_c as u32);

        output.push(BASE64_TABLE[((triple >> 18) & 0x3F) as usize] as char);
        output.push(BASE64_TABLE[((triple >> 12) & 0x3F) as usize] as char);
        output.push(BASE64_TABLE[((triple >> 6) & 0x3F) as usize] as char);
        output.push(BASE64_TABLE[(triple & 0x3F) as usize] as char);
    }

    if (len % 3) == 1 {
        output.pop();
        output.pop();
        output.push('=');
    } else if (len % 3) == 2 {
        output.pop();
        output.push('=');
    }

    output
}

pub fn g_mult_sse_byte(first: u8, second: u8) -> u8 {
    let mut product = 0;
    let mut carry = 0;
    for i in 0..8 {
        if second & 1 == 1 {
            product ^= first.rotate_left(i);
        }
        carry <<= 1;
        if first & 0x80 == 0x80 {
            carry |= 0x01;
        }
        first <<= 1;
    }
    if carry & 0x1B == 0x1B {
        product ^= 0x1B;
    }
    product
}

pub fn g_mult_sse(first: __m128i, second: __m128i) -> __m128i {
    let mut result = _mm_setzero_si128();
    for i in 0..8 {
        if _mm_movemask_epi8(second) & (1 << i) != 0 {
            result = _mm_xor_si128(result, _mm_slli_si128(first, i));
        }
        first = _mm_slli_si128(first, 1);
        if _mm_movemask_epi8(first) & 0x80 != 0 {
            result = _mm_xor_si128(result, _mm_set1_epi8(0x1B));
        }
    }
    result
}

pub fn columns_sse(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let mut col = [_mm_setzero_si128(), _mm_setzero_si128(), _mm_setzero_si128(), _mm_setzero_si128()];
        for r in 0..4 {
            let value = _mm_set1_epi8(state[r][c]);
            col[0] = _mm_xor_si128(col[0], _mm_mullo_epi8(value, _mm_set1_epi8(2)));
            col[1] = _mm_xor_si128(col[1], _mm_mullo_epi8(value, _mm_set1_epi8(3)));
            col[2] = _mm_xor_si128(col[2], value);
            col[3] = _mm_xor_si128(col[3], _mm_mullo_epi8(value, _mm_set1_epi8(2)));
        }
        for r in 0..4 {
            state[r][c] = _mm_extract_epi8(col[r % 4], 0) as u8;
        }
    }
}
```

### FILE: src/cipher.rs

```rust
use crate::aes::{NB, NR};
use std::arch::x86_64::*;

pub fn cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = [
        [in_data[0], in_data[1], in_data[2], in_data[3]],
        [in_data[4], in_data[5], in_data[6], in_data[7]],
        [in_data[8], in_data[9], in_data[10], in_data[11]],
        [in_data[12], in_data[13], in_data[14], in_data[15]],
    ];

    add(&mut state, &w[..4 * NB]);

    for round in 1..NR {
        sub(&mut state);
        shift(&mut state);
        columns_sse(&mut state);
        add(&mut state, &w[round * 4 * NB..(round + 1) * 4 * NB]);
    }

    sub(&mut state);
    shift(&mut state);
    add(&mut state, &w[NR * 4 * NB..(NR + 1) * 4 * NB]);

    for r in 0..4 {
        for c in 0..NB {
            out[c * 4 + r] = state[r][c];
        }
    }
}

pub fn inv_cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = [
        [in_data[0], in_data[1], in_data[2], in_data[3]],
        [in_data[4], in_data[5], in_data[6], in_data[7]],
        [in_data[8], in_data[9], in_data[10], in_data[11]],
        [in_data[12], in_data[13], in_data[14], in_data[15]],
    ];

    add(&mut state, &w[NR * 4 * NB..(NR + 1) * 4 * NB]);

    for round in (1..NR).rev() {
        inv_shift(&mut state);
        inv_sub(&mut state);
        add(&mut state, &w[round * 4 * NB..(round + 1) * 4 * NB]);
        inv_columns_sse(&mut state);
    }

    inv_shift(&mut state);
    inv_sub(&mut state);
    add(&mut state, &w[..4 * NB]);

    for r in 0..4 {
        for c in 0..NB {
            out[c * 4 + r] = state[r][c];
        }
    }
}
```

### FILE: src/cipher_utils.rs

```rust
use crate::aes::{NB, NR};
use std::arch::x86_64::*;

pub fn g_mult(first: u8, second: u8) -> u8 {
    let mut product = 0;
    let mut carry = 0;
    for i in 0..8 {
        if second & 1 == 1 {
            product ^= first.rotate_left(i);
        }
        carry <<= 1;
        if first & 0x80 == 0x80 {
            carry |= 0x01;
        }
        first <<= 1;
    }
    if carry & 0x1B == 0x1B {
        product ^= 0x1B;
    }
    product
}

pub fn sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let row = _mm_loadu_si128((state[i]).as_ptr() as *const __m128i);
        let subbed_row = _mm_xor_si128(row, _mm_loadu_si128(crate::aes::SBOX.as_ptr()));
        _mm_storeu_si128((state[i]).as_mut_ptr() as *mut __m128i, subbed_row);
    }
}

pub fn inv_sub(state: &mut [[u8; NB]; 4]) {
    for i in 0..4 {
        let row = _mm_loadu_si128((state[i]).as_ptr() as *const __m128i);
        let subbed_row = _mm_xor_si128(row, _mm_loadu_si128(crate::aes::RSBOX.as_ptr()));
        _mm_storeu_si128((state[i]).as_mut_ptr() as *mut __m128i, subbed_row);
    }
}
```

### FILE: src/keys.rs

```rust
use crate::aes::{NB, NR, NK};
use std::arch::x86_64::*;
use std::mem::MaybeUninit;

pub fn add(state: &mut [[u8; NB]; 4], round_key: &[[u8; NB]; 4]) {
    for r in 0..4 {
        for c in 0..NB {
            state[r][c] ^= round_key[r][c];
        }
    }
}

pub fn expansion(key: &[u8; 4 * NK], w: &mut [u8; 4 * NB * (NR + 1)]) {
    let mut words = [0u32; 4 * (NK + 1)];
    for i in 0..NK {
        words[i] = u32::from_le_bytes([
            key[i * 4],
            key[i * 4 + 1],
            key[i * 4 + 2],
            key[i * 4 + 3],
        ]);
    }

    for i in NK..4 * (NK + 1) {
        let temp = words[i - 1];
        if i % NK == 0 {
            let t = temp.rotate_right(8) ^ temp.rotate_right(16) ^ temp.rotate_right(24) ^ u32::from_le_bytes([0x01, 0x02, 0x04, 0x08])[i / NK - 1];
            words[i] = (g_mult(t, 0x02) ^ g_mult(g_mult(t, 0x03), 0x05) ^ t) ^ words[i - NK];
        } else if NK > 6 && i % NK == 4 {
            words[i] = g_mult(g_mult(g_mult(g_mult(words[i - 1], 0x02), 0x02), 0x02), 0x03) ^ words[i - NK];
        } else {
            words[i] = words[i - 1] ^ words[i - NK];
        }
    }

    for i in 0..4 * (NR + 1) {
        let word = words[i];
        w[i * 4] = (word & 0xFF) as u8;
        w[i * 4 + 1] = ((word >> 8) & 0xFF) as u8;
        w[i * 4 + 2] = ((word >> 16) & 0xFF) as u8;
        w[i * 4 + 3] = ((word >> 24) & 0xFF) as u8;
    }
}
```

### FILE: src/matrix.rs

```rust
use crate::aes::{NB, NR};
use std::arch::x86_64::*;

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let mut col = [_mm_setzero_si128(), _mm_setzero_si128(), _mm_setzero_si128(), _mm_setzero_si128()];
        for r in 0..4 {
            let value = _mm_set1_epi8(state[r][c]);
            col[0] = _mm_xor_si128(col[0], _mm_mullo_epi8(value, _mm_set1_epi8(0x02)));
            col[1] = _mm_xor_si128(col[1], _mm_mullo_epi8(value, _mm_set1_epi8(0x03)));
            col[2] = _mm_xor_si128(col[2], value);
            col[3] = _mm_xor_si128(col[3], _mm_mullo_epi8(value, _mm_set1_epi8(0x02)));
        }
        for r in 0..4 {
            state[r][c] = _mm_extract_epi8(col[r % 4], 0) as u8;
        }
    }
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut temp_state = [[0u8; NB]; 4];
    for c in 0..NB {
        let mut col = [_mm_setzero_si128(), _mm_setzero_si128(), _mm_setzero_si128(), _mm_setzero_si128()];
        for r in 0..4 {
            let value = _mm_set1_epi8(state[r][c]);
            col[0] = _mm_xor_si128(col[0], _mm_mullo_epi8(value, _mm_set1_epi8(0x0E)));
            col[1] = _mm_xor_si128(col[1], _mm_mullo_epi8(value, _mm_set1_epi8(0x0B)));
            col[2] = _mm_xor_si128(col[2], _mm_mullo_epi8(value, _mm_set1_epi8(0x0D)));
            col[3] = _mm_xor_si128(col[3], _mm_mullo_epi8(value, _mm_set1_epi8(0x09)));
        }
        for r in 0..4 {
            state[r][c] = _mm_extract_epi8(col[r % 4], 0) as u8;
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
    output[input_len..].fill(pad_value as u8);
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