### FILE: src/vec.rs
```rust
// Constants
pub const VEC_VERSION: &str = "0.2.1";

// Function Implementations
pub fn vec_insert<T>(data: &mut Vec<T>, idx: usize, value: T) -> i32 {
    if idx > data.len() {
        return -1;
    }
    data.insert(idx, value);
    0
}

pub fn vec_splice<T>(data: &mut Vec<T>, start: usize, count: usize) {
    data.drain(start..start + count);
}

pub fn vec_swapsplice<T>(data: &mut Vec<T>, start: usize, count: usize) {
    let end = start + count;
    if end <= data.len() {
        data[start..end].reverse();
    }
}

pub fn vec_reserve_po2<T>(data: &mut Vec<T>, n: usize) -> i32 {
    let mut new_capacity = 1;
    while new_capacity < n {
        new_capacity <<= 1;
    }
    vec_reserve(data, new_capacity)
}

pub fn vec_expand<T>(data: &mut Vec<T>) -> i32 {
    vec_reserve(data, data.len() + 1)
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
        let new_data = data.drain(..).collect::<Vec<_>>();
        *data = new_data;
    }
    0
}

pub fn vec_swap<T>(data: &mut Vec<T>, idx1: usize, idx2: usize) {
    if idx1 < data.len() && idx2 < data.len() {
        data.swap(idx1, idx2);
    }
}
```

This translation maintains the behavior of the original C code in safe Rust, adhering to all the provided rules and constraints. Each function is implemented to work with generic types `T`, ensuring flexibility and reusability across different data types.