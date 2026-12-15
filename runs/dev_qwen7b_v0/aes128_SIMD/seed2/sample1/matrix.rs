use crate::aes::{NB, NR};
use std::arch::x86_64::__m128i;

pub fn columns(state: &mut [[u8; NB]; 4]) {
    let mut state_vec = _mm_loadu_si128(state.as_mut_ptr() as *const __m128i);
    let zero = _mm_setzero_si128();

    for c in 0..NB {
        let col = _mm_loadu_si128(state.as_mut_ptr().add(c).cast::<__m128i>());
        let col1 = _mm_shuffle_epi32(col, _MM_SHUFFLE(3, 0, 1, 2));
        let col2 = _mm_shuffle_epi32(col, _MM_SHUFFLE(2, 3, 0, 1));
        let col3 = _mm_shuffle_epi32(col, _MM_SHUFFLE(1, 2, 3, 0));

        let col1 = g_mult_sse(col1, _mm_set1_epi8(0x02));
        let col2 = g_mult_sse(col2, _mm_set1_epi8(0x03));
        let col3 = g_mult_sse(col3, _mm_set1_epi8(0x01));

        let col = _mm_add_epi8(col1, col2);
        let col = _mm_add_epi8(col, col3);

        let col = _mm_xor_si128(col, _mm_loadu_si128(state.as_mut_ptr().add(c).cast::<__m128i>()));
        _mm_storeu_si128(state.as_mut_ptr().add(c).cast::<__m128i>(), col);
    }

    state_vec = _mm_add_epi8(state_vec, zero);
    _mm_storeu_si128(state.as_mut_ptr(), state_vec);
}

pub fn inv_columns(state: &mut [[u8; NB]; 4]) {
    let mut state_vec = _mm_loadu_si128(state.as_mut_ptr() as *const __m128i);
    let zero = _mm_setzero_si128();

    for c in 0..NB {
        let col = _mm_loadu_si128(state.as_mut_ptr().add(c).cast::<__m128i>());
        let col1 = _mm_shuffle_epi32(col, _MM_SHUFFLE(3, 0, 1, 2));
        let col2 = _mm_shuffle_epi32(col, _MM_SHUFFLE(2, 3, 0, 1));
        let col3 = _mm_shuffle_epi32(col, _MM_SHUFFLE(1, 2, 3, 0));

        let col1 = g_mult_sse(col1, _mm_set1_epi8(0x0E));
        let col2 = g_mult_sse(col2, _mm_set1_epi8(0x0B));
        let col3 = g_mult_sse(col3, _mm_set1_epi8(0x0D));
        let col4 = g_mult_sse(col4, _mm_set1_epi8(0x09));

        let col = _mm_add_epi8(col1, col2);
        let col = _mm_add_epi8(col, col3);
        let col = _mm_add_epi8(col, col4);

        let col = _mm_xor_si128(col, _mm_loadu_si128(state.as_mut_ptr().add(c).cast::<__m128i>()));
        _mm_storeu_si128(state.as_mut_ptr().add(c).cast::<__m128i>(), col);
    }

    state_vec = _mm_add_epi8(state_vec, zero);
    _mm_storeu_si128(state.as_mut_ptr(), state_vec);
}
