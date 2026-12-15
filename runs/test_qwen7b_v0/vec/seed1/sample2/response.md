### FILE: src/vec.rs
```rust
// Constants
pub const VEC_VERSION: &str = "0.2.1";

// Struct Definitions
pub struct Vec<T> {
    pub data: Vec<T>,
    pub length: usize,
    pub capacity: usize,
}

impl<T> Vec<T> {
    // Function Implementations
    pub fn new() -> Self {
        Vec {
            data: Vec::new(),
            length: 0,
            capacity: 0,
        }
    }

    pub fn init(&mut self) {
        self.data.clear();
        self.length = 0;
        self.capacity = 0;
    }

    pub fn deinit(&mut self) {
        self.init();
    }

    pub fn push(&mut self, val: T) -> i32 {
        if self.expand().is_err() {
            return -1;
        }
        self.data.push(val);
        self.length += 1;
        0
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.length == 0 {
            None
        } else {
            self.length -= 1;
            Some(self.data.pop().unwrap())
        }
    }

    pub fn splice(&mut self, start: usize, count: usize) {
        self.data.drain(start..(start + count));
        self.length -= count;
    }

    pub fn swapsplice(&mut self, start: usize, count: usize) {
        let end = self.length.saturating_sub(count);
        self.data[start..end].rotate_right(count);
    }

    pub fn insert(&mut self, idx: usize, val: T) -> i32 {
        if self.expand().is_err() {
            return -1;
        }
        self.data.insert(idx, val);
        self.length += 1;
        0
    }

    pub fn sort<F>(&mut self, mut compare: F)
    where
        F: FnMut(&T, &T) -> std::cmp::Ordering,
    {
        self.data.sort_by(compare);
    }

    pub fn reserve_po2(&mut self, n: usize) -> i32 {
        let n2 = if n == 0 { 1 } else { 1 << n.trailing_zeros() };
        self.reserve(n2)
    }

    pub fn expand(&mut self) -> Result<(), std::alloc::AllocError> {
        if self.length + 1 > self.capacity {
            self.capacity = if self.capacity == 0 { 1 } else { self.capacity << 1 };
            self.data.reserve(self.capacity - self.data.len());
        }
        Ok(())
    }

    pub fn reserve(&mut self, n: usize) -> i32 {
        if n > self.capacity {
            self.capacity = n;
            self.data.reserve(self.capacity - self.data.len());
        }
        0
    }

    pub fn compact(&mut self) -> i32 {
        if self.length == 0 {
            self.deinit();
        } else {
            self.data.truncate(self.length);
            self.capacity = self.length;
        }
        0
    }

    pub fn swap(&mut self, idx1: usize, idx2: usize) {
        self.data.swap(idx1, idx2);
    }

    pub fn truncate(&mut self, len: usize) {
        self.length = self.length.min(len);
    }

    pub fn clear(&mut self) {
        self.length = 0;
    }

    pub fn first(&self) -> Option<&T> {
        self.data.first()
    }

    pub fn last(&self) -> Option<&T> {
        self.data.last()
    }

    pub fn pusharr(&mut self, arr: &[T])
    where
        T: Clone,
    {
        if self.reserve(arr.len()).is_err() {
            return;
        }
        self.data.extend_from_slice(arr);
        self.length += arr.len();
    }

    pub fn extend(&mut self, other: &Self)
    where
        T: Clone,
    {
        self.pusharr(&other.data);
    }

    pub fn find(&self, val: &T) -> Option<usize>
    where
        T: PartialEq,
    {
        self.data.iter().position(|x| x == val)
    }

    pub fn remove(&mut self, val: &T)
    where
        T: PartialEq,
    {
        if let Some(idx) = self.find(val) {
            self.splice(idx, 1);
        }
    }

    pub fn reverse(&mut self) {
        self.data.reverse();
    }

    pub fn foreach<F>(&self, mut f: F)
    where
        F: FnMut(&T),
    {
        for item in &self.data {
            f(item);
        }
    }

    pub fn foreach_mut<F>(&mut self, mut f: F)
    where
        F: FnMut(&mut T),
    {
        for item in &mut self.data {
            f(item);
        }
    }

    pub fn foreach_ptr<F>(&self, mut f: F)
    where
        F: FnMut(&T),
    {
        for item in &self.data {
            f(item);
        }
    }

    pub fn foreach_ptr_mut<F>(&mut self, mut f: F)
    where
        F: FnMut(&mut T),
    {
        for item in &mut self.data {
            f(item);
        }
    }
}

// Type Aliases
pub type VecVoid = Vec<*const ()>;
pub type VecStr = Vec<&str>;
pub type VecInt = Vec<i32>;
pub type VecChar = Vec<u8>;
pub type VecFloat = Vec<f32>;
pub type VecDouble = Vec<f64>;
```

This Rust implementation mirrors the behavior of the provided C code, using the Rust standard library's `Vec` type to manage dynamic arrays. The `Vec` struct contains pointers to dynamically allocated memory, similar to the C version, but using Rust's safer abstractions. Each function has been translated to match the C API as closely as possible while adhering to Rust's safety guarantees.