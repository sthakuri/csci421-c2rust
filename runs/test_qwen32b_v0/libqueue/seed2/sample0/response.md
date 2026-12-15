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
        let new_node = Box::new(QueueNode {
            value,
            next: None,
        });

        let raw_new_node = Box::into_raw(new_node);

        if self.tail.is_null() {
            // Queue was empty, set both head and tail to the new node
            self.head = Some(unsafe { Box::from_raw(raw_new_node) });
            self.tail = raw_new_node;
        } else {
            // Append the new node to the end of the queue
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
        let result = old_head.value;

        match old_head.next {
            Some(next) => {
                self.head = Some(next);
            }
            None => {
                self.tail = std::ptr::null_mut(); // Queue is now empty
            }
        }

        self.size -= 1;
        Some(result)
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
        while let Some(_) = self.pop() {}
    }
}
```

This Rust implementation mirrors the behavior of the C code while adhering to Rust's safety guarantees. The use of `Box::into_raw` and `unsafe` blocks in `push` and `back` is necessary to handle the raw pointer for the tail, but these are used carefully to ensure memory safety. The `free` method simply pops all elements, which implicitly drops them and frees their memory.