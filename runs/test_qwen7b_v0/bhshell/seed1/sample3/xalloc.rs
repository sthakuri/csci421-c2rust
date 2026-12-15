use std::alloc::{alloc, dealloc, handle_alloc_error, Layout};
use std::mem;
use std::ptr;

/// Reallocates a vector of bytes to a new size.
/// In C, this was 'void* xrealloc(void* ptr, size_t size)'.
pub fn xrealloc(data: Vec<u8>, new_size: usize) -> Vec<u8> {
    let old_layout = Layout::array::<u8>(data.len()).unwrap();
    let new_layout = Layout::array::<u8>(new_size).unwrap();
    let ptr = unsafe { realloc(ptr::addr_of!(data[0]), old_layout, new_layout.size()) };

    if ptr.is_null() {
        handle_alloc_error(new_layout);
    }

    unsafe { Vec::from_raw_parts(ptr as *mut u8, new_size, new_size) }
}

/// Allocates a new vector of bytes of the specified size.
/// In C, this was 'void* xmalloc(size_t size)'.
pub fn xmalloc(size: usize) -> Vec<u8> {
    let layout = Layout::array::<u8>(size).unwrap();
    let ptr = unsafe { alloc(layout) };

    if ptr.is_null() {
        handle_alloc_error(layout);
    }

    unsafe { Vec::from_raw_parts(ptr as *mut u8, size, size) }
}
