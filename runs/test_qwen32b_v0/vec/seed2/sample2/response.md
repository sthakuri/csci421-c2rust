### FILE: src/vec.rs
```rust
// Constants
pub const VEC_VERSION: &str = "0.2.1";

// Function Declarations
pub fn vec_insert<T>(data: &mut Vec<T>, idx: usize, value: T) -> i32 {
    if idx > data.len() {
        return -1;
    }
    data.insert(idx, value);
    0
}

pub fn vec_splice<T>(data: &mut Vec<T>, start: usize, count: usize) {
    if start + count > data.len() {
        return;
    }
    data.drain(start..start + count);
}

pub fn vec_swapsplice<T>(data: &mut Vec<T>, start: usize, count: usize) {
    let len = data.len();
    if start + count > len {
        return;
    }
    let end = len - count;
    for i in 0..count {
        data.swap(start + i, end + i);
    }
    data.truncate(end);
}

pub fn vec_reserve_po2<T>(data: &mut Vec<T>, n: usize) -> i32 {
    if n == 0 {
        return 0;
    }
    let mut n2 = 1;
    while n2 < n {
        n2 <<= 1;
    }
    data.reserve(n2 - data.capacity());
    0
}

pub fn vec_expand<T>(data: &mut Vec<T>) -> i32 {
    if data.len() + 1 > data.capacity() {
        data.reserve(1);
    }
    0
}

pub fn vec_reserve<T>(data: &mut Vec<T>, n: usize) -> i32 {
    if n > data.capacity() {
        data.reserve(n - data.capacity());
    }
    0
}

pub fn vec_compact<T>(data: &mut Vec<T>) -> i32 {
    data.shrink_to_fit();
    0
}

pub fn vec_swap<T>(data: &mut Vec<T>, idx1: usize, idx2: usize) {
    if idx1 != idx2 && idx1 < data.len() && idx2 < data.len() {
        data.swap(idx1, idx2);
    }
}
```

This Rust implementation mirrors the behavior of the provided C code, ensuring that all operations on the vector are performed safely without using `unsafe` blocks. Each function handles the corresponding operation from the C code, respecting the constraints and logic present in the original implementation.