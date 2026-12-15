### FILE: src/queue.rs
```rust
use std::ptr;

struct QueueNode<T> {
    value: T,
    next: Option<Box<QueueNode<T>>>,
}

pub struct Queue<T> {
    pub head: Option<Box<QueueNode<T>>>,
    pub tail: Option<*mut QueueNode<T>>,
    pub size: usize,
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
        let new_tail = Box::new(QueueNode { value, next: None });
        let raw_tail: *mut QueueNode<T> = Box::into_raw(new_tail);

        match self.tail.take() {
            Some(old_tail_ptr) => unsafe {
                (*old_tail_ptr).next.replace(Box::from_raw(raw_tail));
            },
            None => {
                self.head = Some(unsafe { Box::from_raw(raw_tail) });
            }
        }

        self.tail = Some(raw_tail);
        self.size += 1;
    }

    /// Removes and returns the value at the front of the queue.
    pub fn pop(&mut self) -> Option<T> {
        self.head.take().map(|node| {
            self.head = node.next;
            if self.head.is_none() {
                self.tail.take();
            }
            self.size -= 1;
            node.value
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
        while let Some(mut node) = self.head.take() {
            self.head = node.next.take();
            drop(node);
        }
        self.tail.take();
        self.size = 0;
    }
}
```