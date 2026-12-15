pub fn xrealloc(mut data: Vec<u8>, new_size: usize) -> Vec<u8> {
    data.resize(new_size, 0);
    data
}

pub fn xmalloc(size: usize) -> Vec<u8> {
    vec![0; size]
}
