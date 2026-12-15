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

    i = 4 * NK;
    while i < 4 * NB * (NR + 1) {
        let temp = w[i - 1];
        if i % (4 * NK) == 0 {
            let temp_bytes: [u8; 4] = temp.to_le_bytes();
            let temp_bytes = [
                g_mult(0x02, temp_bytes[0]),
                g_mult(0x02, temp_bytes[1]),
                g_mult(0x02, temp_bytes[2]),
                g_mult(0x02, temp_bytes[3]),
            ];
            let temp = u32::from_le_bytes(temp_bytes);
            let temp_bytes = [
                crate::base64::BASE64_TABLE.as_bytes().iter().position(|&x| x == temp_bytes[0]).unwrap() as u8,
                crate::base64::BASE64_TABLE.as_bytes().iter().position(|&x| x == temp_bytes[1]).unwrap() as u8,
                crate::base64::BASE64_TABLE.as_bytes().iter().position(|&x| x == temp_bytes[2]).unwrap() as u8,
                crate::base64::BASE64_TABLE.as_bytes().iter().position(|&x| x == temp_bytes[3]).unwrap() as u8,
            ];
            let temp = u32::from_le_bytes(temp_bytes);
            w[i] = temp.to_le_bytes()[0] ^ 0x01;
        } else if NK > 6 && (i % (4 * NK) == 4) {
            let temp_bytes: [u8; 4] = temp.to_le_bytes();
            let temp_bytes = [
                g_mult(0x02, temp_bytes[0]),
                g_mult(0x02, temp_bytes[1]),
                g_mult(0x02, temp_bytes[2]),
                g_mult(0x02, temp_bytes[3]),
            ];
            let temp = u32::from_le_bytes(temp_bytes);
            let temp_bytes = [
                crate::base64::BASE64_TABLE.as_bytes().iter().position(|&x| x == temp_bytes[0]).unwrap() as u8,
                crate::base64::BASE64_TABLE.as_bytes().iter().position(|&x| x == temp_bytes[1]).unwrap() as u8,
                crate::base64::BASE64_TABLE.as_bytes().iter().position(|&x| x == temp_bytes[2]).unwrap() as u8,
                crate::base64::BASE64_TABLE.as_bytes().iter().position(|&x| x == temp_bytes[3]).unwrap() as u8,
            ];
            let temp = u32::from_le_bytes(temp_bytes);
            w[i] = temp;
        } else {
            w[i] = temp;
        }
        i += 1;
    }
}
