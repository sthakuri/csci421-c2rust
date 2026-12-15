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
        let new_node = Box::new(QueueNode { value, next: None });
        let raw_new_node: *mut _ = Box::into_raw(new_node);

        if self.tail.is_null() {
            // Queue was empty, so update both head and tail
            self.head = Some(unsafe { Box::from_raw(raw_new_node) });
            self.tail = raw_new_node;
        } else {
            // Append to the end of the queue
            unsafe {
                (*self.tail).next = Some(Box::from_raw(raw_new_node));
            }
            self.tail = raw_new_node;
        }

        self.size += 1;
    }

    /// Removes and returns the value at the front of the queue.
    pub fn pop(&mut self) -> Option<T> {
        self.head.take().map(|old_head| {
            self.head = old_head.next;
            if self.head.is_none() {
                self.tail = std::ptr::null_mut(); // Queue became empty
            }
            self.size -= 1;
            old_head.value
        })
    }

    /// Returns a reference to the value at the front of the queue.
    pub fn front(&self) -> Option<&T> {
        self.head.as_ref().map(|node| &node.value)
    }

    /// Returns a reference to the value at the back of the queue.
    pub fn back(&self) -> Option<&T> {
        if self.tail.is_null() {
            None
        } else {
            Some(unsafe { &(*self.tail).value })
        }
    }

    /// Frees all nodes in the queue.
    pub fn free(&mut self) {
        while self.pop().is_some() {}
    }
}

impl<T> Drop for Queue<T> {
    fn drop(&mut self) {
        self.free();
    }
}
```

This Rust implementation mirrors the behavior of the provided C code while adhering to Rust's safety guarantees. The use of raw pointers for the tail pointer allows efficient appending to the queue, similar to the C implementation. The `Drop` implementation ensures that the queue is fully freed when it goes out of scope.