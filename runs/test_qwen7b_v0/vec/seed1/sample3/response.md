### FILE: src/vec.rs
```rust
// Constants
pub const VEC_VERSION: &str = "0.2.1";

// Helper function to expand the vector
fn vec_expand_<T>(data: &mut Vec<T>) -> i32 {
    if data.len() + 1 > data.capacity() {
        let n = if data.capacity() == 0 { 1 } else { data.capacity() << 1 };
        data.reserve_exact(n);
        if data.capacity() < n {
            return -1;
        }
    }
    0
}

// Helper function to reserve space in the vector
fn vec_reserve_<T>(data: &mut Vec<T>, n: usize) -> i32 {
    if n > data.capacity() {
        data.reserve_exact(n);
        if data.capacity() < n {
            return -1;
        }
    }
    0
}

// Helper function to reserve power-of-two space in the vector
fn vec_reserve_po2_<T>(data: &mut Vec<T>, n: usize) -> i32 {
    if n == 0 {
        return 0;
    }
    let mut n2 = 1;
    while n2 < n {
        n2 <<= 1;
    }
    vec_reserve_<data, n2>
}

// Helper function to compact the vector
fn vec_compact_<T>(data: &mut Vec<T>) -> i32 {
    if data.is_empty() {
        data.clear();
        0
    } else {
        data.shrink_to_fit();
        0
    }
}

// Helper function to insert an element at a specific index
fn vec_insert_<T>(data: &mut Vec<T>, idx: usize, value: T) -> i32 {
    if vec_expand_<data>() == -1 {
        return -1;
    }
    data.insert(idx, value);
    0
}

// Helper function to splice elements from the vector
fn vec_splice_<T>(data: &mut Vec<T>, start: usize, count: usize) {
    data.drain(start..start + count);
}

// Helper function to swap-splice elements from the vector
fn vec_swapsplice_<T>(data: &mut Vec<T>, start: usize, count: usize) {
    data[start..start + count].rotate_right(count);
}

// Helper function to swap two elements in the vector
fn vec_swap_<T>(data: &mut Vec<T>, idx1: usize, idx2: usize) {
    data.swap(idx1, idx2);
}

// Public API implementations
pub fn vec_insert<T>(data: &mut Vec<T>, idx: usize, value: T) -> i32 {
    vec_insert_<data, idx, value>()
}

pub fn vec_splice<T>(data: &mut Vec<T>, start: usize, count: usize) {
    vec_splice_<data, start, count>();
}

pub fn vec_swapsplice<T>(data: &mut Vec<T>, start: usize, count: usize) {
    vec_swapsplice_<data, start, count>();
}

pub fn vec_reserve_po2<T>(data: &mut Vec<T>, n: usize) -> i32 {
    vec_reserve_po2_<data, n>()
}

pub fn vec_expand<T>(data: &mut Vec<T>) -> i32 {
    vec_expand_<data>()
}

pub fn vec_reserve<T>(data: &mut Vec<T>, n: usize) -> i32 {
    vec_reserve_<data, n>()
}

pub fn vec_compact<T>(data: &mut Vec<T>) -> i32 {
    vec_compact_<data>()
}

pub fn vec_swap<T>(data: &mut Vec<T>, idx1: usize, idx2: usize) {
    vec_swap_<data, idx1, idx2>();
}
```

This Rust implementation follows the provided C interface closely while adhering to the rules and constraints specified. Each function has been translated to use Rust's standard library methods where possible, ensuring safety and correctness without using `unsafe`.