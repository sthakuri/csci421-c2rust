### FILE: src/vec.rs
```rust
// Constants
pub const VEC_VERSION: &str = "0.2.1";

// Helper function to calculate the next power of two
fn next_power_of_two(n: usize) -> usize {
    if n <= 1 {
        1
    } else {
        let mut result = n;
        result |= result >> 1;
        result |= result >> 2;
        result |= result >> 4;
        result |= result >> 8;
        result |= result >> 16;
        result += 1;
        result
    }
}

// Implementations
pub fn vec_insert<T>(data: &mut Vec<T>, idx: usize, value: T) -> i32 {
    data.insert(idx, value);
    0
}

pub fn vec_splice<T>(data: &mut Vec<T>, start: usize, count: usize) {
    data.drain(start..start + count);
}

pub fn vec_swapsplice<T>(data: &mut Vec<T>, start: usize, count: usize) {
    for i in start..start + count {
        data.swap(i, data.len() - 1 - (i - start));
    }
    data.truncate(data.len() - count);
}

pub fn vec_reserve_po2<T>(data: &mut Vec<T>, n: usize) -> i32 {
    let new_capacity = next_power_of_two(n);
    data.reserve_exact(new_capacity.saturating_sub(data.capacity()));
    if data.capacity() < new_capacity {
        -1
    } else {
        0
    }
}

pub fn vec_expand<T>(data: &mut Vec<T>) -> i32 {
    data.push(Default::default());
    0
}

pub fn vec_reserve<T>(data: &mut Vec<T>, n: usize) -> i32 {
    data.reserve(n);
    if data.capacity() < n {
        -1
    } else {
        0
    }
}

pub fn vec_compact<T>(data: &mut Vec<T>) -> i32 {
    data.shrink_to_fit();
    0
}

pub fn vec_swap<T>(data: &mut Vec<T>, idx1: usize, idx2: usize) {
    data.swap(idx1, idx2);
}
```

This Rust code provides implementations for the functions defined in the C header file `vec.h`. It uses the Rust standard library's `Vec` type and implements the functionality in a way that is safe and idiomatic Rust. Each function has been translated to match the behavior of the corresponding C function as closely as possible while adhering to Rust's ownership and borrowing rules.