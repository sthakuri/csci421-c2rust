pub fn pad_buffer(input: &[u8], input_len: usize, output: &mut Vec<u8>, output_len: &mut usize) {
    let block_size = 16;
    let padded_len = ((input_len + block_size - 1) / block_size) * block_size;
    output.resize(padded_len, 0);
    output[..input_len].copy_from_slice(input);
    output[input_len] = (padded_len - input_len) as u8;
    *output_len = padded_len;
}

pub fn remove_padding(input: &[u8], input_len: usize) -> usize {
    if input_len == 0 {
        return 0;
    }
    let pad_value = input[input_len - 1];
    if pad_value == 0 || pad_value > 16 || pad_value as usize > input_len {
        return input_len;
    }
    for i in input_len - pad_value as usize..input_len {
        if input[i] != pad_value {
            return input_len;
        }
    }
    input_len - pad_value as usize
}
