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
        let mut new_node = Box::new(QueueNode { value, next: None });
        let new_tail_ptr = &mut *new_node as *mut _;
        if self.tail.is_none() {
            self.head = Some(new_node);
        } else {
            unsafe {
                (*self.tail.unwrap()).next = Some(new_node);
            }
        }
        self.tail = Some(new_tail_ptr);
        self.size += 1;
    }
    /// Removes and returns the value at the front of the queue.
    pub fn pop(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }
        let old_head = self.head.take().unwrap();
        let value = old_head.value;
        self.head = old_head.next;
        if self.head.is_none() {
            self.tail = None;
        }
        self.size -= 1;
        Some(value)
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
        while !self.is_empty() {
            self.pop();
        }
    }
}
```