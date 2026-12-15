use std::alloc::{GlobalAlloc, Layout, System};
use std::error::Error;

struct XAlloc;

unsafe impl GlobalAlloc for XAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = System.alloc(layout);
        if ptr.is_null() {
            eprintln!("Allocation error");
            std::process::exit(1);
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout);
    }
}

fn xmalloc(size: usize) -> Vec<u8> {
    let layout = Layout::array::<u8>(size).unwrap();
    unsafe { Box::from_raw(GlobalAlloc::alloc(XAlloc, layout) as *mut [u8; size]).to_vec() }
}

fn xrealloc(data: Vec<u8>, new_size: usize) -> Vec<u8> {
    let old_layout = Layout::array::<u8>(data.len()).unwrap();
    let new_layout = Layout::array::<u8>(new_size).unwrap();
    let ptr = unsafe { GlobalAlloc::realloc(XAlloc, data.into_boxed_slice().into_raw(), new_layout) };
    if ptr.is_null() {
        eprintln!("Reallocation error");
        std::process::exit(1);
    }
    unsafe { Box::from_raw(ptr as *mut [u8; new_size]).to_vec() }
}
