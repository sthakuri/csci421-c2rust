### FILE: src/queue.rs
```rust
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
        let new_tail_ptr: *mut QueueNode<T> = &*new_tail;

        match self.tail.take() {
            Some(old_tail_ptr) => unsafe {
                (*old_tail_ptr).next = Some(new_tail);
            },
            None => {
                self.head = Some(new_tail);
            }
        }

        self.tail = Some(new_tail_ptr);
        self.size += 1;
    }

    /// Removes and returns the value at the front of the queue.
    pub fn pop(&mut self) -> Option<T> {
        self.head.take().map(|node| {
            let value = node.value;
            self.head = node.next;
            self.size -= 1;

            if self.is_empty() {
                self.tail = None;
            }

            value
        })
    }

    /// Returns a reference to the value at the front of the queue.
    pub fn front(&self) -> Option<&T> {
        self.head.as_ref().map(|node| &node.value)
    }

    /// Returns a reference to the value at the back of the queue.
    pub fn back(&self) -> Option<&T> {
        unsafe { self.tail.map(|ptr| &(*ptr).value) }
    }

    /// Frees all nodes in the queue.
    pub fn free(&mut self) {
        while let Some(_) = self.pop() {}
    }
}
```