pub fn pad_buffer(input: &[u8], input_len: usize, output: &mut Vec<u8>, output_len: &mut usize) {
    let block_size = 16;
    let padded_len = ((input_len / block_size) + 1) * block_size;
    let mut padded_data = vec![0u8; padded_len];
    padded_data[..input_len].copy_from_slice(input);
    let pad_value = padded_len - input_len;
    padded_data[input_len..padded_len].fill(pad_value);
    *output = padded_data;
    *output_len = padded_len;
}
pub fn remove_padding(input: &[u8], input_len: usize) -> usize {
    if input.is_empty() {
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
