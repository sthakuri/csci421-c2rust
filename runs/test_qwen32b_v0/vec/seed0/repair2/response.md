To fix the compilation errors, we need to ensure that the type `T` implements the `Clone` trait, as required by the `cloned()` method. We will add the `Clone` trait bound to the function signatures where necessary. Here is the corrected version of the `src/vec.rs` file:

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

pub fn vec_swapsplice<T: Clone>(data: &mut Vec<T>, start: usize, count: usize) {
    if start + count > data.len() {
        return;
    }
    let end = data.len();
    let to_move: Vec<_> = data[end - count..end].iter().cloned().collect();
    data.drain(start..start + count);
    data.extend(to_move);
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

This version ensures that the `vec_swapsplice` function works correctly by requiring the `Clone` trait for `T`, which is necessary for cloning elements when moving them around in the vector. All other functions remain unchanged.