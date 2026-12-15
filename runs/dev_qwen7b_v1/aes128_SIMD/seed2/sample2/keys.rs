use crate::aes::{NB, NR, NK};
use std::mem::transmute_copy;

pub fn add(state: &mut [[u8; NB]; 4], round_key: &[[u8; NB]; 4]) {
    for i in 0..4 {
        for j in 0..NB {
            state[i][j] ^= round_key[i][j];
        }
    }
}

pub fn expansion(key: &[u8; 4 * NK], w: &mut [u8; 4 * NB * (NR + 1)]) {
    let rcon = [
        0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x1b, 0x36,
    ];

    let mut temp = [0u8; 4];
    w[..4].copy_from_slice(key);

    for i in 4..4 * (NK + NR + 1) {
        temp.copy_from_slice(&w[i - 4]);
        if i % (4 * NK) == 0 {
            g_mult(&mut temp, rcon[i / (4 * NK)], 0);
            for j in 0..4 {
                temp[j] ^= key[j];
            }
        } else if NK > 6 && i % (4 * NK) == 4 {
            g_mult_by_2(&mut temp);
            g_mult_by_2(&mut temp);
            g_mult_by_2(&mut temp);
            g_mult_by_2(&mut temp);
        }
        w[i] = temp[0];
        w[i + 1] = temp[1];
        w[i + 2] = temp[2];
        w[i + 3] = temp[3];
    }
}

fn g_mult(a: &mut [u8; 4], b: u8, carry: u8) {
    for i in 0..4 {
        if b & 1 == 1 {
            a[i] ^= carry;
        }
        if carry & 0x80 == 0x80 {
            carry = 0x1b;
        } else {
            carry = 0;
        }
        carry <<= 1;
    }
}

fn g_mult_by_2(a: &mut [u8; 4]) {
    let mut carry = 0;
    for i in 0..4 {
        let new_carry = a[i] & 0x80;
        a[i] = (a[i] << 1) | carry;
        carry = new_carry;
    }
    if carry == 0x80 {
        a[0] ^= 0x1b;
    }
}
