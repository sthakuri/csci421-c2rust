use base64;

pub fn pad_buffer(input: &[u8], input_len: usize, output: &mut Vec<u8>, output_len: &mut usize) {
    let mut padded_data = input.to_vec();
    while padded_data.len() % 16 != 0 {
        padded_data.push(padded_data.len() as u8);
    }
    *output = padded_data;
    *output_len = padded_data.len();
}

pub fn remove_padding(input: &[u8], input_len: usize) -> usize {
    let mut i = input_len;
    while i > 0 && input[i - 1] == input_len as u8 {
        i -= 1;
    }
    i
}
