use std::io;
use std::mem;
use std::ptr;

/// Reallocates a vector of bytes to a new size.
/// In C, this was 'void* xrealloc(void* ptr, size_t size)'.
pub fn xrealloc(data: Vec<u8>, new_size: usize) -> Vec<u8> {
    let mut new_data = Vec::with_capacity(new_size);
    new_data.extend_from_slice(&data);
    new_data.resize(new_size, 0);
    new_data
}

/// Allocates a new vector of bytes of the specified size.
/// In C, this was 'void* xmalloc(size_t size)'.
pub fn xmalloc(size: usize) -> Vec<u8> {
    Vec::with_capacity(size)
}
