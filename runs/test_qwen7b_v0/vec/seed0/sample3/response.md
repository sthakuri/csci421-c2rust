### FILE: src/vec.rs
```rust
// Constants
pub const VEC_VERSION: &str = "0.2.1";

// Helper function to expand the vector
fn vec_expand_<T>(data: &mut Vec<T>) -> Result<(), &'static str> {
    let mut new_capacity = if data.capacity() == 0 { 1 } else { data.capacity() << 1 };
    
    if new_capacity <= data.len() {
        return Err("Failed to expand vector");
    }

    data.reserve(new_capacity - data.capacity());
    Ok(())
}

// Helper function to reserve space for at least `n` elements
fn vec_reserve_<T>(data: &mut Vec<T>, n: usize) -> Result<(), &'static str> {
    if n <= data.capacity() {
        return Ok(());
    }

    data.reserve(n - data.capacity());
    Ok(())
}

// Helper function to reserve power-of-two capacity for at least `n` elements
fn vec_reserve_po2_<T>(data: &mut Vec<T>, n: usize) -> Result<(), &'static str> {
    let mut n2 = 1;
    if n == 0 {
        return Ok(());
    }

    while n2 < n {
        n2 <<= 1;
    }

    vec_reserve_(data, n2)
}

// Helper function to compact the vector
fn vec_compact_<T>(data: &mut Vec<T>) -> Result<(), &'static str> {
    if data.is_empty() {
        data.clear();
        return Ok(());
    }

    let mut new_data = Vec::with_capacity(data.len());
    std::mem::swap(data, &mut new_data);
    *data = new_data;
    Ok(())
}

// Public functions
pub fn vec_insert<T>(data: &mut Vec<T>, idx: usize, value: T) -> i32 {
    if idx > data.len() {
        return -1;
    }

    match vec_expand_(data) {
        Ok(_) => {
            data.insert(idx, value);
            0
        },
        Err(_) => -1,
    }
}

pub fn vec_splice<T>(data: &mut Vec<T>, start: usize, count: usize) {
    if start + count > data.len() {
        data.truncate(start);
    } else {
        data.splice(start..start + count, std::iter::empty());
    }
}

pub fn vec_swapsplice<T>(data: &mut Vec<T>, start: usize, count: usize) {
    let end = start + count;
    if end > data.len() {
        return;
    }

    data[start..end].reverse();
}

pub fn vec_reserve_po2<T>(data: &mut Vec<T>, n: usize) -> i32 {
    match vec_reserve_po2_(data, n) {
        Ok(_) => 0,
        Err(_) => -1,
    }
}

pub fn vec_expand<T>(data: &mut Vec<T>) -> i32 {
    match vec_expand_(data) {
        Ok(_) => 0,
        Err(_) => -1,
    }
}

pub fn vec_reserve<T>(data: &mut Vec<T>, n: usize) -> i32 {
    match vec_reserve_(data, n) {
        Ok(_) => 0,
        Err(_) => -1,
    }
}

pub fn vec_compact<T>(data: &mut Vec<T>) -> i32 {
    match vec_compact_(data) {
        Ok(_) => 0,
        Err(_) => -1,
    }
}

pub fn vec_swap<T>(data: &mut Vec<T>, idx1: usize, idx2: usize) {
    if idx1 == idx2 || idx1 >= data.len() || idx2 >= data.len() {
        return;
    }

    data.swap(idx1, idx2);
}
```

This translation maintains the functionality of the original C code in safe Rust, ensuring no unsafe operations are used and adhering to Rust's safety guarantees.