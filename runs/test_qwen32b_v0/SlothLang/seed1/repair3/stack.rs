use crate::{parser, throw, slothvm};

#[derive(Clone)]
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
        Stack {
            top: Some(bottom_node.clone()),
            bottom: Some(bottom_node),
        }
    }

    pub fn push(&mut self, x: i32) {
        let new_node = Box::new(ListNode {
            data: x,
            next: self.top.clone(),
        });
        self.top = Some(new_node);
    }

    pub fn is_empty(&self) -> bool {
        self.top.as_ref().map_or(true, |top| top.next.is_none())
    }

    pub fn pop(&mut self) -> Option<i32> {
        if self.is_empty() {
            return None;
        }

        let old_top = self.top.take().unwrap();
        self.top = old_top.next;
        Some(old_top.data)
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

        while let Some(node) = current {
            if node.next.is_none() {
                break;
            }
            print!("{} ", node.data);
            current = node.next.as_ref();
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
