use crate::aes::{NB, NR};
use std::mem::transmute;

pub fn cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = transmute::<[u8; 4 * NB], [[u8; NB]; 4]>(*in_data);
    add(&mut state, &transmute::<[u8; 4 * NB], [[u8; NB]; 4]>(w[0..4 * NB]));
    for round in 1..NR {
        sub(&mut state);
        shift(&mut state);
        columns(&mut state);
        add(&mut state, &transmute::<[u8; 4 * NB], [[u8; NB]; 4]>(w[round * 4 * NB..(round + 1) * 4 * NB]));
    }
    sub(&mut state);
    shift(&mut state);
    add(&mut state, &transmute::<[u8; 4 * NB], [[u8; NB]; 4]>(w[NR * 4 * NB..(NR + 1) * 4 * NB]));
    *out = transmute::<[[u8; NB]; 4], [u8; 4 * NB]>(state);
}

pub fn inv_cipher(in_data: &[u8; 4 * NB], out: &mut [u8; 4 * NB], w: &[u8; 4 * NB * (NR + 1)]) {
    let mut state = transmute::<[u8; 4 * NB], [[u8; NB]; 4]>(*in_data);
    add(&mut state, &transmute::<[u8; 4 * NB], [[u8; NB]; 4]>(w[NR * 4 * NB..(NR + 1) * 4 * NB]));
    for round in (1..NR).rev() {
        inv_shift(&mut state);
        inv_sub(&mut state);
        add(&mut state, &transmute::<[u8; 4 * NB], [[u8; NB]; 4]>(w[round * 4 * NB..(round + 1) * 4 * NB]));
        inv_columns(&mut state);
    }
    inv_shift(&mut state);
    inv_sub(&mut state);
    add(&mut state, &transmute::<[u8; 4 * NB], [[u8; NB]; 4]>(w[0..4 * NB]));
    *out = transmute::<[[u8; NB]; 4], [u8; 4 * NB]>(state);
}
