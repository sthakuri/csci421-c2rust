use std::fmt;

pub struct ListNode {
    pub data: i32,
    pub next: Option<Box<ListNode>>,
}

impl fmt::Display for ListNode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.data)?;
        if let Some(next) = &self.next {
            write!(f, " {}", next)?;
        }
        Ok(())
    }
}

pub struct Stack {
    pub top: Option<Box<ListNode>>,
    pub bottom: Option<Box<ListNode>>,
}

impl Stack {
    pub fn new() -> Self {
        Stack {
            top: None,
            bottom: None,
        }
    }

    pub fn push(&mut self, x: i32) {
        let new_node = Box::new(ListNode { data: x, next: self.top.take() });
        self.top = Some(new_node);
        if self.bottom.is_none() {
            self.bottom = self.top.clone();
        }
    }

    pub fn is_empty(&self) -> bool {
        self.top.is_none()
    }

    pub fn pop(&mut self) -> Option<i32> {
        self.top.take().map(|node| {
            self.top = node.next;
            if self.top.is_none() {
                self.bottom = None;
            }
            node.data
        })
    }

    pub fn peek(&self, pos: usize) -> Option<i32> {
        let mut current = &self.top;
        for _ in 0..pos {
            if let Some(node) = current {
                current = &node.next;
            } else {
                return None;
            }
        }
        current.map(|node| node.data)
    }

    pub fn print(&self) {
        print!("|");
        if let Some(top) = &self.top {
            print!("{}", top);
        }
        println!();
    }
}

impl Drop for Stack {
    fn drop(&mut self) {
        while let Some(_) = self.pop() {}
    }
}
