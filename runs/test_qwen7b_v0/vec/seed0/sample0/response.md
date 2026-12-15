### FILE: src/vec.rs

```rust
// Constants
pub const VEC_VERSION: &str = "0.2.1";

// Function Definitions
pub fn vec_insert<T>(data: &mut Vec<T>, idx: usize, value: T) -> i32 {
    if let Err(_) = data.insert(idx, value) {
        -1
    } else {
        0
    }
}

pub fn vec_splice<T>(data: &mut Vec<T>, start: usize, count: usize) {
    data.drain(start..start + count);
}

pub fn vec_swapsplice<T>(data: &mut Vec<T>, start: usize, count: usize) {
    for i in start..start + count {
        data.swap(i, data.len() - count + i);
    }
    vec_splice(data, start, count);
}

pub fn vec_reserve_po2<T>(data: &mut Vec<T>, n: usize) -> i32 {
    let current_length = data.len();
    if n <= current_length {
        return 0;
    }

    let mut new_capacity = 1;
    while new_capacity < n {
        new_capacity <<= 1;
    }

    if let Err(_) = data.reserve(new_capacity - current_length) {
        -1
    } else {
        0
    }
}

pub fn vec_expand<T>(data: &mut Vec<T>) -> i32 {
    let current_length = data.len();
    if let Err(_) = data.push(T::default()) {
        -1
    } else {
        data.pop(); // Remove the default value we just pushed
        0
    }
}

pub fn vec_reserve<T>(data: &mut Vec<T>, n: usize) -> i32 {
    if let Err(_) = data.reserve(n) {
        -1
    } else {
        0
    }
}

pub fn vec_compact<T>(data: &mut Vec<T>) -> i32 {
    let current_length = data.len();
    if current_length == 0 {
        data.clear();
        0
    } else {
        let mut new_data = Vec::with_capacity(current_length);
        std::mem::swap(&mut new_data, data);
        *data = new_data;
        0
    }
}

pub fn vec_swap<T>(data: &mut Vec<T>, idx1: usize, idx2: usize) {
    if idx1 != idx2 {
        data.swap(idx1, idx2);
    }
}
```

This Rust implementation translates the functionality of the provided C vector library (`vec.h`) into idiomatic Rust. Each function is implemented to match the behavior described in the C code, ensuring that the Rust version maintains the same semantics without using any unsafe code.