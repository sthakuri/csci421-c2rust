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
    let len = data.len();
    if start >= len || count == 0 {
        return;
    }
    let end = std::cmp::min(start + count, len);
    data.drain(start..end);
}

pub fn vec_swapsplice<T>(data: &mut Vec<T>, start: usize, count: usize) {
    let len = data.len();
    if start >= len || count == 0 {
        return;
    }
    let end = std::cmp::min(start + count, len);
    let swap_start = len - count;
    for i in 0..count {
        data.swap(start + i, swap_start + i);
    }
    data.truncate(len - count);
}

pub fn vec_reserve_po2<T>(data: &mut Vec<T>, n: usize) -> i32 {
    if n == 0 {
        return 0;
    }
    let mut n2 = 1;
    while n2 < n {
        n2 <<= 1;
    }
    data.reserve_exact(n2 - data.len());
    0
}

pub fn vec_expand<T>(data: &mut Vec<T>) -> i32 {
    if data.len() + 1 > data.capacity() {
        let new_capacity = if data.capacity() == 0 { 1 } else { data.capacity() * 2 };
        data.reserve_exact(new_capacity - data.len());
    }
    0
}

pub fn vec_reserve<T>(data: &mut Vec<T>, n: usize) -> i32 {
    if n > data.capacity() {
        data.reserve_exact(n - data.len());
    }
    0
}

pub fn vec_compact<T>(data: &mut Vec<T>) -> i32 {
    if data.len() == 0 {
        data.clear();
    } else {
        data.shrink_to_fit();
    }
    0
}

pub fn vec_swap<T>(data: &mut Vec<T>, idx1: usize, idx2: usize) {
    if idx1 == idx2 || idx1 >= data.len() || idx2 >= data.len() {
        return;
    }
    data.swap(idx1, idx2);
}
```

This Rust code mirrors the behavior of the provided C code while adhering to the rules specified. It uses Rust's `Vec` type to manage dynamic arrays and ensures that all operations are safe and idiomatic.