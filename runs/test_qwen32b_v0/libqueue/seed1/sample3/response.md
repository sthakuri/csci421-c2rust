### FILE: src/queue.rs
```rust
struct QueueNode<T> {
    value: T,
    next: Option<Box<QueueNode<T>>>,
}

pub struct Queue<T> {
    head: Option<Box<QueueNode<T>>>,
    tail: *mut QueueNode<T>, // Tail for efficient appending
    size: usize,
}

impl<T> Queue<T> {
    /// Creates a new, empty queue.
    pub fn new() -> Self {
        Queue {
            head: None,
            tail: std::ptr::null_mut(),
            size: 0,
        }
    }

    /// Checks if the queue is empty.
    pub fn is_empty(&self) -> bool {
        self.size == 0
    }

    /// Adds a value to the back of the queue.
    pub fn push(&mut self, value: T) {
        let new_node = Box::new(QueueNode {
            value,
            next: None,
        });

        if self.is_empty() {
            self.head = Some(new_node);
            self.tail = Box::into_raw(self.head.as_mut().unwrap());
        } else unsafe {
            (*self.tail).next = Some(new_node);
            self.tail = Box::into_raw((*self.tail).next.as_mut().unwrap());
        }

        self.size += 1;
    }

    /// Removes and returns the value at the front of the queue.
    pub fn pop(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }

        let mut old_head = self.head.take().unwrap();
        self.head = old_head.next.take();
        self.size -= 1;

        if self.is_empty() {
            self.tail = std::ptr::null_mut();
        }

        Some(old_head.value)
    }

    /// Returns a reference to the value at the front of the queue.
    pub fn front(&self) -> Option<&T> {
        self.head.as_ref().map(|node| &node.value)
    }

    /// Returns a reference to the value at the back of the queue.
    pub fn back(&self) -> Option<&T> {
        if self.is_empty() {
            return None;
        }

        unsafe { Some(&(*self.tail).value) }
    }

    /// Frees all nodes in the queue.
    pub fn free(&mut self) {
        while let Some(_) = self.pop() {}
    }
}

impl<T> Drop for Queue<T> {
    fn drop(&mut self) {
        self.free();
    }
}
```

This Rust implementation mirrors the behavior of the original C code while adhering to Rust's safety guarantees. The `Queue` struct uses a raw pointer for the tail to allow efficient appending, similar to the C implementation. The `Drop` trait is implemented to ensure that all nodes are freed when the `Queue` is dropped.