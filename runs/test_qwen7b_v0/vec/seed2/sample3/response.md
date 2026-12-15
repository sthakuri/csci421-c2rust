### FILE: src/vec.rs

```rust
// Constants
pub const VEC_VERSION: &str = "0.2.1";

// Helper function to calculate the next power of two greater than or equal to `n`
fn next_power_of_two(n: usize) -> usize {
    let mut npot = 1;
    while npot < n {
        npot <<= 1;
    }
    npot
}

// Function Implementations
pub fn vec_insert<T>(data: &mut Vec<T>, idx: usize, value: T) -> i32 {
    if idx > data.len() {
        return -1;
    }

    data.insert(idx, value);
    0
}

pub fn vec_splice<T>(data: &mut Vec<T>, start: usize, count: usize) {
    data.drain(start..(start + count));
}

pub fn vec_swapsplice<T>(data: &mut Vec<T>, start: usize, count: usize) {
    if start + count > data.len() {
        return;
    }

    for i in 0..count {
        data.swap(start + i, data.len() - count + i);
    }
    data.truncate(data.len() - count);
}

pub fn vec_reserve_po2<T>(data: &mut Vec<T>, n: usize) -> i32 {
    let new_capacity = next_power_of_two(n);
    if new_capacity <= data.capacity() {
        return 0;
    }

    data.reserve_exact(new_capacity - data.capacity());
    0
}

pub fn vec_expand<T>(data: &mut Vec<T>) -> i32 {
    vec_reserve_po2(data, data.len() + 1)
}

pub fn vec_reserve<T>(data: &mut Vec<T>, n: usize) -> i32 {
    if n <= data.capacity() {
        return 0;
    }

    data.reserve_exact(n - data.capacity());
    0
}

pub fn vec_compact<T>(data: &mut Vec<T>) -> i32 {
    let new_capacity = data.len();
    if new_capacity == data.capacity() {
        return 0;
    }

    let new_data = data.drain(..).collect::<Vec<_>>();
    *data = new_data;
    0
}

pub fn vec_swap<T>(data: &mut Vec<T>, idx1: usize, idx2: usize) {
    if idx1 >= data.len() || idx2 >= data.len() {
        return;
    }

    data.swap(idx1, idx2);
}
```

This Rust implementation follows the behavior of the provided C code as closely as possible while adhering to Rust's safety guarantees. Each function has been translated to match the corresponding C functionality, ensuring that the Rust version maintains the same behavior.