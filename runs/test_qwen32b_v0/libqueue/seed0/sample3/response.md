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
        let new_node = Box::new(QueueNode {
            value,
            next: None,
        });

        match self.tail {
            Some(tail_ptr) => unsafe {
                (*tail_ptr).next = Some(new_node);
            },
            None => {
                self.head = Some(new_node);
            }
        }

        self.tail = Some(Box::into_raw(new_node));
        self.size += 1;
    }

    /// Removes and returns the value at the front of the queue.
    pub fn pop(&mut self) -> Option<T> {
        self.head.take().map(|mut old_head| {
            self.head = old_head.next;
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
        self.tail.map(|tail_ptr| unsafe { &(*tail_ptr).value })
    }

    /// Frees all nodes in the queue.
    pub fn free(&mut self) {
        self.head = None; // Dropping the head will drop the entire list
        self.tail = None;
        self.size = 0;
    }
}
```

This Rust implementation mirrors the behavior of the C code, using idiomatic Rust constructs. The `QueueNode` struct holds the value and a pointer to the next node. The `Queue` struct manages the head and tail of the list and keeps track of the size. The `push`, `pop`, `front`, `back`, and `free` methods provide the same functionality as the C functions. The use of `Option<Box<QueueNode<T>>>` and `Option<*mut QueueNode<T>>` allows for efficient management of the queue's nodes.