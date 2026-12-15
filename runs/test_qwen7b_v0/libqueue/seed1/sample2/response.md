### FILE: src/queue.rs
```rust
struct QueueNode<T> {
    value: T,
    next: Option<Box<QueueNode<T>>>,
}

pub struct Queue<T> {
    pub head: Option<Box<QueueNode<T>>>,
    pub tail: Option<Box<QueueNode<T>>>, // Tail for efficient appending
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
        self.size += 1;

        if self.tail.is_none() {
            self.head = Some(new_tail.clone());
            self.tail = Some(new_tail);
        } else {
            unsafe {
                (*self.tail.as_mut().unwrap()).next = Some(new_tail);
            }
            self.tail = Some(new_tail);
        }
    }

    /// Removes and returns the value at the front of the queue.
    pub fn pop(&mut self) -> Option<T> {
        self.size -= 1;
        self.head.take().map(|node| {
            self.head = node.next;
            if self.head.is_none() {
                self.tail = None;
            }
            node.value
        })
    }

    /// Returns a reference to the value at the front of the queue.
    pub fn front(&self) -> Option<&T> {
        self.head.as_ref().map(|node| &node.value)
    }

    /// Returns a reference to the value at the back of the queue.
    pub fn back(&self) -> Option<&T> {
        self.tail.as_ref().map(|node| &node.value)
    }

    /// Frees all nodes in the queue.
    pub fn free(&mut self) {
        while let Some(_) = self.pop() {}
    }
}
```