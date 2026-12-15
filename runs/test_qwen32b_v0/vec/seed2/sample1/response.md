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
    if start >= data.len() || count > data.len() - start {
        return;
    }
    let end = data.len();
    data.splice(start..start + count, data[end - count..end].iter().cloned());
    data.truncate(end - count);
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
        data.reserve(data.len() + 1);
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
    if data.is_empty() {
        data.clear();
    } else {
        data.shrink_to_fit();
    }
    0
}

pub fn vec_swap<T>(data: &mut Vec<T>, idx1: usize, idx2: usize) {
    if idx1 == idx2 {
        return;
    }
    if idx1 < data.len() && idx2 < data.len() {
        data.swap(idx1, idx2);
    }
}
```

This Rust code provides safe implementations of the vector manipulation functions from the original C code. It uses Rust's `Vec` type to handle dynamic arrays and its built-in methods to perform operations like insertion, splicing, swapping, and resizing. The function signatures and behavior are designed to match the C code as closely as possible while adhering to Rust's safety guarantees.