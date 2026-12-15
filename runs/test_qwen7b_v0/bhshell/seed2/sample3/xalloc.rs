pub fn xmalloc(size: usize) -> Vec<u8> {
    vec![0; size]
}

pub fn xrealloc(data: Vec<u8>, new_size: usize) -> Vec<u8> {
    let mut new_data = vec![0; new_size];
    new_data[..data.len()].copy_from_slice(&data);
    new_data
}
