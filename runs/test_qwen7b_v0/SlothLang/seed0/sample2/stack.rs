#[derive(Debug)]
pub struct ListNode {
    pub data: i32,
    pub next: Option<Box<ListNode>>,
}

#[derive(Debug)]
pub struct Stack {
    pub top: Option<Box<ListNode>>,
    pub bottom: Option<Box<ListNode>>,
}

impl Stack {
    pub fn new() -> Self {
        Self {
            top: None,
            bottom: None,
        }
    }

    pub fn push(&mut self, x: i32) {
        let new_node = Box::new(ListNode { data: x, next: None });
        if self.top.is_none() {
            self.bottom = Some(new_node.clone());
        }
        new_node.next = self.top.take();
        self.top = Some(new_node);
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
            current = current.as_ref()?.next.as_ref()?;
        }
        current.as_ref().map(|node| node.data)
    }

    pub fn print(&self) {
        println!("|");
        let mut current = &self.top;
        while let Some(node) = current {
            print!("{} ", node.data);
            current = &node.next;
        }
        println!("\n");
    }
}

impl Drop for Stack {
    fn drop(&mut self) {
        while let Some(_) = self.pop() {}
    }
}
