use std::alloc::alloc_zeroed;
use std::ptr;

pub fn pad_buffer(input: &[u8], input_len: usize, output: &mut Vec<u8>, output_len: &mut usize) {
    let block_size = 16;
    let padded_len = ((input_len / block_size) + 1) * block_size;
    unsafe {
        let padded_data = alloc_zeroed(std::mem::align_of::<u8>(), padded_len);
        ptr::copy_nonoverlapping(input.as_ptr(), padded_data, input_len);
        let pad_value = padded_len - input_len;
        ptr::write_bytes(padded_data.add(input_len), pad_value, pad_value);
        *output = Vec::from_raw_parts(padded_data, padded_len, padded_len);
        *output_len = padded_len;
    }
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
