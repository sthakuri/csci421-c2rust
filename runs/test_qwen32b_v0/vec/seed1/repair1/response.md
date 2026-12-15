To fix the compilation errors, we need to address the `Copy` trait requirement for `vec_swapsplice`. Since `copy_within` requires `T` to implement `Copy`, we need to restrict the generic type `T` to types that implement `Copy`. However, this might not be the best approach if we want to handle non-`Copy` types. Instead, we can manually swap elements without relying on `copy_within`.

Let's update the `vec_swapsplice` function to handle non-`Copy` types by manually swapping elements:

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
    if start + count <= data.len() {
        data.drain(start..start + count);
    }
}

pub fn vec_swapsplice<T>(data: &mut Vec<T>, start: usize, count: usize) {
    let len = data.len();
    if start + count <= len {
        let end = len - count;
        for i in 0..count {
            data.swap(start + i, end + i);
        }
        data.truncate(end);
    }
}

pub fn vec_reserve_po2<T>(data: &mut Vec<T>, n: usize) -> i32 {
    if n == 0 {
        return 0;
    }
    let mut n2 = 1;
    while n2 < n {
        n2 <<= 1;
    }
    vec_reserve(data, n2)
}

pub fn vec_expand<T>(data: &mut Vec<T>) -> i32 {
    if data.len() + 1 > data.capacity() {
        let new_capacity = if data.capacity() == 0 { 1 } else { data.capacity() << 1 };
        data.reserve(new_capacity - data.capacity());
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
    if data.len() == 0 {
        data.clear();
    } else {
        data.shrink_to_fit();
    }
    0
}

pub fn vec_swap<T>(data: &mut Vec<T>, idx1: usize, idx2: usize) {
    if idx1 != idx2 && idx1 < data.len() && idx2 < data.len() {
        data.swap(idx1, idx2);
    }
}
```

This version of `vec_swapsplice` manually swaps elements, which allows it to work with any type `T`, not just those that implement `Copy`. The rest of the functions remain unchanged. This should resolve the compilation errors.