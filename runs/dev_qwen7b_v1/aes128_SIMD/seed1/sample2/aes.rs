pub const NB: usize = 4;
pub const NR: usize = 10;
pub const NK: usize = 4;

/// Shifts the rows of the state matrix to the left by their row index.
///
/// # Arguments
///
/// * `state` - A mutable reference to the 4x4 state matrix.
pub fn shift(state: &mut [[u8; NB]; 4]) {
    for i in 1..4 {
        let mut temp = [0; NB];
        for j in 0..NB {
            temp[j] = state[i][(j + i) % NB];
        }
        state[i].copy_from_slice(&temp);
    }
}

/// Shifts the rows of the state matrix to the right by their row index.
///
/// # Arguments
///
/// * `state` - A mutable reference to the 4x4 state matrix.
pub fn inv_shift(state: &mut [[u8; NB]; 4]) {
    for i in 1..4 {
        let mut temp = [0; NB];
        for j in 0..NB {
            temp[j] = state[i][(j - i + NB) % NB];
        }
        state[i].copy_from_slice(&temp);
    }
}
