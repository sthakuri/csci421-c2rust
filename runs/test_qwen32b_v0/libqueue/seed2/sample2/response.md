### FILE: src/queue.rs
```rust
struct QueueNode<T> {
    value: T,
    next: Option<Box<QueueNode<T>>>,
}

pub struct Queue<T> {
    pub head: Option<Box<QueueNode<T>>>,
    pub tail: *mut QueueNode<T>, // Tail for efficient appending
    pub size: usize,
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
        let raw_new_node: *mut QueueNode<T> = Box::into_raw(new_node);

        if self.tail.is_null() {
            self.head = Some(unsafe { Box::from_raw(raw_new_node) });
            self.tail = raw_new_node;
        } else {
            unsafe {
                (*self.tail).next = Some(Box::from_raw(raw_new_node));
                self.tail = raw_new_node;
            }
        }

        self.size += 1;
    }

    /// Removes and returns the value at the front of the queue.
    pub fn pop(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }

        let mut old_head = self.head.take().unwrap();
        let raw_old_head: *mut QueueNode<T> = Box::into_raw(old_head);

        self.head = old_head.next;

        if self.head.is_none() {
            self.tail = std::ptr::null_mut();
        }

        self.size -= 1;

        Some(unsafe { Box::from_raw(raw_old_head).value })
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
        while !self.is_empty() {
            self.pop();
        }
    }
}
```

This Rust implementation mirrors the behavior of the provided C code while adhering to Rust's safety guarantees and idioms. The `QueueNode` struct holds the value and a pointer to the next node. The `Queue` struct manages the head and tail pointers, and the size of the queue. The methods `push`, `pop`, `front`, `back`, `is_empty`, and `free` are implemented to match the functionality of their C counterparts.