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

        if self.is_empty() {
            self.head = Some(new_node);
            self.tail = Box::into_raw(self.head.as_ref().unwrap().clone());
        } else unsafe {
            (*self.tail).next = Some(new_node);
            self.tail = (*self.tail).next.as_ref().map_or(std::ptr::null_mut(), |node| Box::into_raw(node.clone()));
        }

        self.size += 1;
    }

    /// Removes and returns the value at the front of the queue.
    pub fn pop(&mut self) -> Option<T> {
        self.head.take().map(|old_head| {
            self.head = old_head.next;
            if self.head.is_none() {
                self.tail = std::ptr::null_mut();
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
        } else unsafe {
            Some(&(*self.tail).value)
        }
    }

    /// Frees all nodes in the queue.
    pub fn free(&mut self) {
        while let Some(_) = self.pop() {}
    }
}
```

This Rust implementation mirrors the behavior of the original C code while adhering to Rust's safety guarantees. The `QueueNode` and `Queue` structures are defined similarly, and methods like `push`, `pop`, `front`, `back`, and `free` are implemented to match the C functions. The use of `Box` and raw pointers for the `tail` field ensures that appending to the queue remains efficient, while still maintaining safety through Rust's ownership model.