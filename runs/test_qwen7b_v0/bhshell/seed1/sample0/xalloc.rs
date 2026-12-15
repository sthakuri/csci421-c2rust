/// Reallocates a vector of bytes to a new size.
/// In C, this was 'void* xrealloc(void* ptr, size_t size)'.
pub fn xrealloc(data: Vec<u8>, new_size: usize) -> Vec<u8> {
    if new_size <= data.len() {
        data.into_iter().take(new_size).collect()
    } else {
        let mut new_data = data;
        new_data.resize(new_size, 0);
        new_data
    }
}

/// Allocates a new vector of bytes of the specified size.
/// In C, this was 'void* xmalloc(size_t size)'.
pub fn xmalloc(size: usize) -> Vec<u8> {
    vec![0; size]
}
