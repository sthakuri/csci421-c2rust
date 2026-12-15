### FILE: src/queue.rs

```rust
struct QueueNode<T> {
    value: T,
    next: Option<Box<QueueNode<T>>>,
}

pub struct Queue<T> {
    pub head: Option<Box<QueueNode<T>>>,
    pub tail: Option<*mut QueueNode<T>>, // Tail for efficient appending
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
        let mut new_node = Box::new(QueueNode {
            value,
            next: None,
        });

        if self.is_empty() {
            self.head = Some(new_node);
            self.tail = Some(Box::into_raw(self.head.as_mut().unwrap()));
        } else {
            unsafe {
                (*self.tail.unwrap()).next = Some(new_node);
            }
            self.tail = Some(unsafe { Box::into_raw((*self.tail.unwrap()).next.as_mut().unwrap()) });
        }

        self.size += 1;
    }

    /// Removes and returns the value at the front of the queue.
    pub fn pop(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }

        let old_head = self.head.take();
        self.head = old_head.as_ref()?.next.clone();

        if self.is_empty() {
            self.tail = None;
        }

        self.size -= 1;

        unsafe { Some(Box::from_raw(old_head?.into_raw()).value) }
    }

    /// Returns a reference to the value at the front of the queue.
    pub fn front(&self) -> Option<&T> {
        self.head.as_ref().map(|node| &node.value)
    }

    /// Returns a reference to the value at the back of the queue.
    pub fn back(&self) -> Option<&T> {
        self.tail.map(|ptr| unsafe { &(*ptr).value })
    }

    /// Frees all nodes in the queue.
    pub fn free(&mut self) {
        let mut current = self.head.take();
        while let Some(mut node) = current {
            current = node.next.take();
        }
        self.tail = None;
        self.size = 0;
    }
}
```