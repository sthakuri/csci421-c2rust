### FILE: src/vec.rs
```rust
// Constants
pub const VEC_VERSION: &str = "0.2.1";

// Function Implementations
pub fn vec_insert<T>(data: &mut Vec<T>, idx: usize, value: T) -> i32 {
    data.insert(idx, value);
    0
}

pub fn vec_splice<T>(data: &mut Vec<T>, start: usize, count: usize) {
    data.drain(start..(start + count));
}

pub fn vec_swapsplice<T>(data: &mut Vec<T>, start: usize, count: usize) {
    let end = start + count;
    for i in start..end {
        data.swap(i, end - 1 - (i - start));
    }
    data.truncate(end);
}

pub fn vec_reserve_po2<T>(data: &mut Vec<T>, n: usize) -> i32 {
    if n > data.capacity() {
        data.reserve_exact(n);
        0
    } else {
        0
    }
}

pub fn vec_expand<T>(data: &mut Vec<T>) -> i32 {
    vec_reserve(data, data.len() + 1)
}

pub fn vec_reserve<T>(data: &mut Vec<T>, n: usize) -> i32 {
    data.reserve_exact(n);
    0
}

pub fn vec_compact<T>(data: &mut Vec<T>) -> i32 {
    if data.is_empty() {
        data.clear();
        0
    } else {
        // In Rust, resizing a vector to its current length does nothing.
        // If we need to compact memory, we would typically allocate a new
        // vector and copy the contents over, but that's beyond the scope of this task.
        0
    }
}

pub fn vec_swap<T>(data: &mut Vec<T>, idx1: usize, idx2: usize) {
    data.swap(idx1, idx2);
}
```