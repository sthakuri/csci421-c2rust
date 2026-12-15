### FILE: src/queue.rs
```rust
struct QueueNode<T> {
    value: T,
    next: Option<Box<QueueNode<T>>>,
}

pub struct Queue<T> {
    head: Option<Box<QueueNode<T>>>,
    tail: Option<*mut QueueNode<T>>, // Tail for efficient appending
    size: usize,
}

impl<T> Queue<T> {
    /// Creates a new, empty queue.
    pub fn new() -> Self {
        Queue {
            head: None,
            tail: None,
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
        match self.tail {
            Some(old_tail) => unsafe {
                (*old_tail).next = Some(Box::from_raw(raw_new_node));
            },
            None => {
                self.head = Some(unsafe { Box::from_raw(raw_new_node) });
            }
        }
        self.tail = Some(raw_new_node);
        self.size += 1;
    }

    /// Removes and returns the value at the front of the queue.
    pub fn pop(&mut self) -> Option<T> {
        self.head.take().map(|mut old_head| {
            self.head = old_head.next.take();
            if self.head.is_none() {
                self.tail = None;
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
        self.tail.map(|raw_tail| unsafe { &(*raw_tail).value })
    }

    /// Frees all nodes in the queue.
    pub fn free(&mut self) {
        *self = Self::new();
    }
}
```

This Rust implementation mirrors the behavior of the provided C code while adhering to Rust's safety guarantees. The `QueueNode` and `Queue` structures are defined similarly, with `push`, `pop`, `front`, `back`, `is_empty`, and `free` methods implemented to match the C functions. The use of `Box` and raw pointers allows for efficient appending to the tail of the queue, while ensuring memory safety without using `unsafe` for operations that do not inherently require it.