/// Allocates a new vector of bytes of the specified size.
pub fn xmalloc(size: usize) -> Vec<u8> {
    vec![0; size]
}

/// Reallocates a vector of bytes to a new size.
pub fn xrealloc(mut data: Vec<u8>, new_size: usize) -> Vec<u8> {
    data.resize(new_size, 0);
    data
}
