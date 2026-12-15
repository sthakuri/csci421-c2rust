/// Allocates a new vector of bytes of the specified size.
/// In C, this was 'void* xmalloc(size_t size)'.
pub fn xmalloc(size: usize) -> Vec<u8> {
    vec![0u8; size]
}

/// Reallocates a vector of bytes to a new size.
/// In C, this was 'void* xrealloc(void* ptr, size_t size)'.
pub fn xrealloc(mut data: Vec<u8>, new_size: usize) -> Vec<u8> {
    if new_size <= data.len() {
        data.truncate(new_size);
    } else {
        let additional = new_size - data.len();
        data.extend(std::iter::repeat(0u8).take(additional));
    }
    data
}
