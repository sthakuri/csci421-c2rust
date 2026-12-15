use crate::{parser, throw};
use std::fmt;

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
        if let Some(node) = self.top.take() {
            self.top = node.next;
            if self.top.is_none() {
                self.bottom = None;
            }
            Some(node.data)
        } else {
            None
        }
    }

    pub fn peek(&self, pos: usize) -> Option<i32> {
        let mut current = self.top.as_ref();
        let mut count = pos;
        while current.is_some() && count > 0 {
            current = current.unwrap().next.as_ref();
            count -= 1;
        }
        current.map(|node| node.data)
    }

    pub fn print(&self) {
        print!("|");
        let mut current = self.top.as_ref();
        while current.is_some() {
            print!("{} ", current.unwrap().data);
            current = current.unwrap().next.as_ref();
        }
        println!();
    }
}

impl Drop for Stack {
    fn drop(&mut self) {
        while let Some(_) = self.pop() {}
    }
}
