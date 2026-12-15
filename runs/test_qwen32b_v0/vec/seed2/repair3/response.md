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
    if start < len && start + count <= len {
        let end = len - count;
        data.splice(start..start + count, data[end..len].iter().cloned());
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
    data.reserve_exact(n2 - data.capacity());
    0
}

pub fn vec_expand<T>(data: &mut Vec<T>) -> i32 {
    if data.len() == data.capacity() {
        data.reserve_exact(data.capacity().max(1) * 2);
    }
    0
}

pub fn vec_reserve<T>(data: &mut Vec<T>, n: usize) -> i32 {
    if n > data.capacity() {
        data.reserve_exact(n - data.capacity());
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
    if idx1 != idx2 && idx1 < data.len() && idx2 < data.len() {
        data.swap(idx1, idx2);
    }
}
```

To fix the compilation errors, we need to ensure that the type `T` implements the `Clone` trait when necessary. In this case, `vec_swapsplice` requires `T` to be `Clone` because we are using `iter().cloned()` to create an iterator that yields cloned values. Therefore, we will restrict the type parameter `T` to implement `Clone` for `vec_swapsplice`.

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

pub fn vec_swapsplice<T: Clone>(data: &mut Vec<T>, start: usize, count: usize) {
    let len = data.len();
    if start < len && start + count <= len {
        let end = len - count;
        data.splice(start..start + count, data[end..len].iter().cloned());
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
    data.reserve_exact(n2 - data.capacity());
    0
}

pub fn vec_expand<T>(data: &mut Vec<T>) -> i32 {
    if data.len() == data.capacity() {
        data.reserve_exact(data.capacity().max(1) * 2);
    }
    0
}

pub fn vec_reserve<T>(data: &mut Vec<T>, n: usize) -> i32 {
    if n > data.capacity() {
        data.reserve_exact(n - data.capacity());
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
    if idx1 != idx2 && idx1 < data.len() && idx2 < data.len() {
        data.swap(idx1, idx2);
    }
}
```

This version should compile without errors, as `vec_swapsplice` now requires `T` to be `Clone`, which satisfies the requirement for `iter().cloned()`.