use crate::{parser, throw, slothvm};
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
        Stack { top: None, bottom: None }
    }
    pub fn push(&mut self, x: i32) {
        let new_node = Box::new(ListNode { data: x, next: None });
        if let Some(bottom) = &self.bottom {
            bottom.as_mut().next = Some(new_node);
        } else {
            self.top = Some(new_node.clone());
        }
        self.bottom = Some(new_node);
    }
    pub fn is_empty(&self) -> bool {
        self.top.is_none()
    }
    pub fn pop(&mut self) -> Option<i32> {
        if let Some(top) = self.top.take() {
            self.top = top.next;
            if self.top.is_none() {
                self.bottom = None;
            }
            Some(top.data)
        } else {
            None
        }
    }
    pub fn peek(&self, pos: usize) -> Option<i32> {
        let mut node = self.top.as_ref();
        for _ in 0..pos {
            if let Some(next) = node.as_ref()?.next.as_ref() {
                node = Some(next);
            } else {
                return None;
            }
        }
        node.map(|node| node.data)
    }
    pub fn print(&self) {
        print!("|");
        let mut node = self.top.as_ref();
        while let Some(n) = node {
            print!("{} ", n.data);
            node = n.next.as_ref();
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
