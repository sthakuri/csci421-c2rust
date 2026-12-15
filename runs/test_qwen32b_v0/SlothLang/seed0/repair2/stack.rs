use crate::{parser, throw, slothvm};

#[derive(Clone, PartialEq)]
pub struct ListNode {
    pub data: i32,
    pub next: Option<Box<ListNode>>,
}

pub struct Stack {
    pub top: Option<Box<ListNode>>,
    pub bottom: Option<Box<ListNode>>,
}

impl Stack {
    pub fn new() -> Self {
        let bottom_node = Box::new(ListNode { data: 0, next: None });
        let bottom_ref = Some(bottom_node.clone());
        Stack {
            top: bottom_ref.clone(),
            bottom: bottom_ref,
        }
    }

    pub fn push(&mut self, x: i32) {
        let new_node = Box::new(ListNode { data: x, next: self.top.clone() });
        self.top = Some(new_node);
    }

    pub fn is_empty(&self) -> bool {
        self.top.as_ref() == self.bottom.as_ref()
    }

    pub fn pop(&mut self) -> Option<i32> {
        if self.is_empty() {
            return None;
        }

        let popped_node = self.top.take().unwrap();
        self.top = popped_node.next;

        Some(popped_node.data)
    }

    pub fn peek(&self, pos: usize) -> Option<i32> {
        let mut current = self.top.as_ref();
        let mut current_pos = 0;

        while current.is_some() && current_pos < pos {
            current = current.unwrap().next.as_ref();
            current_pos += 1;
        }

        current.map(|node| node.data)
    }

    pub fn print(&self) {
        let mut current = self.top.as_ref();
        print!("|");

        while current.is_some() && current.as_ref().unwrap() != self.bottom.as_ref().unwrap() {
            print!("{} ", current.unwrap().data);
            current = current.unwrap().next.as_ref();
        }
        println!();
    }
}

impl Drop for Stack {
    fn drop(&mut self) {
        while !self.is_empty() {
            self.pop();
        }
    }
}
