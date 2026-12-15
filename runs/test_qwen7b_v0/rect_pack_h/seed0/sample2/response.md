### FILE: src/rect_pack.rs
```rust
use std::cmp::Ordering;

/// Output information for a packed rectangle
#[derive(Debug, Clone, Copy)]
pub struct RectOutInfo {
    /// X coordinate in the packed layout
    pub x: i32,
    /// Y coordinate in the packed layout
    pub y: i32,
    /// Whether the rectangle was successfully packed
    pub packed: bool,
    /// The page number where the rectangle was packed (for multi-page packing)
    pub page: i32,
}
impl Default for RectOutInfo {
    fn default() -> Self {
        Self {
            x: 0,
            y: 0,
            packed: false,
            page: 0,
        }
    }
}

/// A rectangle to be packed
#[derive(Debug, Clone)]
pub struct Rect {
    /// Unique identifier for the rectangle
    pub id: i32,
    /// Width of the rectangle
    pub w: i32,
    /// Height of the rectangle
    pub h: i32,
    /// Output information after packing
    pub info: RectOutInfo,
}

impl Rect {
    /// Create a new rectangle with the given dimensions
    pub fn new(id: i32, width: i32, height: i32) -> Self {
        Self {
            id,
            w: width,
            h: height,
            info: RectOutInfo::default(),
        }
    }
}

/// Rectangle packer using a binary tree algorithm
pub struct RectPacker;

impl RectPacker {
    /// Pack rectangles into a bin of the given maximum dimensions
    ///
    /// # Arguments
    ///
    /// * `max_w` - Maximum width of the packing area
    /// * `max_h` - Maximum height of the packing area
    /// * `paging` - Whether to allow multiple pages for packing
    /// * `rects` - Mutable slice of rectangles to pack
    ///
    /// # Returns
    ///
    /// `true` if all rectangles were successfully packed, `false` otherwise
    pub fn pack(max_w: i32, max_h: i32, paging: bool, rects: &mut [Rect]) -> bool {
        let mut root = Some(BinNode::new(0, 0, max_w, max_h));
        let mut all_packed = true;

        for rect in rects.iter_mut() {
            let node = root.as_ref().and_then(|root| root.find(rect.w, rect.h));
            if let Some(node) = node {
                rect.info.x = node.x;
                rect.info.y = node.y;
                rect.info.packed = true;
                root.as_mut().unwrap().split(node.x, node.y, node.w, node.h);
            } else {
                let mut node = root.take();
                loop {
                    if let Some(new_node) = node.as_mut().unwrap().grow(rect, max_w, max_h) {
                        rect.info.x = new_node.x;
                        rect.info.y = new_node.y;
                        rect.info.packed = true;
                        all_packed = false;
                        root = Some(*new_node);
                        break;
                    } else {
                        node = root.take();
                    }
                }
            }
        }

        all_packed
    }
}

/// A node in the binary tree used for rectangle packing
struct BinNode {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    used: bool,
    right: Option<Box<BinNode>>,
    down: Option<Box<BinNode>>,
}

impl BinNode {
    /// Create a new bin node with the given dimensions
    fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self {
            x,
            y,
            w,
            h,
            used: false,
            right: None,
            down: None,
        }
    }

    /// Find a node in the tree that can fit a rectangle of the given dimensions
    fn find(&self, w: i32, h: i32) -> Option<&BinNode> {
        if self.used {
            self.right.as_ref().and_then(|right| right.find(w, h))
                .or_else(|| self.down.as_ref().and_then(|down| down.find(w, h)))
        } else if w <= self.w && h <= self.h {
            Some(self)
        } else {
            None
        }
    }

    /// Split this node after placing a rectangle of the given dimensions
    fn split(&mut self, x: i32, y: i32, w: i32, h: i32) {
        self.used = true;
        self.down.replace(Box::new(BinNode::new(x, y + h, self.w, self.h - h)));
        self.right.replace(Box::new(BinNode::new(x + w, y, self.w - w, h)));
    }

    /// Grow the bin to the right to accommodate a rectangle
    fn grow_right(&mut self, rect: &Rect, max_w: i32, max_h: i32) -> Option<&BinNode> {
        if rect.w <= self.w && (rect.h + self.h) <= max_h {
            self.used = true;
            self.down.replace(Box::new(BinNode::new(self.x, self.y + rect.h, self.w, self.h - rect.h)));
            self.right.replace(Box::new(BinNode::new(self.x + rect.w, self.y, rect.w, self.h)));
            self.right.as_ref().map(|right| &**right)
        } else {
            None
        }
    }

    /// Grow the bin downward to accommodate a rectangle
    fn grow_down(&mut self, rect: &Rect, max_w: i32, max_h: i32) -> Option<&BinNode> {
        if rect.h <= self.h && (rect.w + self.w) <= max_w {
            self.used = true;
            self.down.replace(Box::new(BinNode::new(self.x, self.y + rect.h, self.w, self.h - rect.h)));
            self.right.replace(Box::new(BinNode::new(self.x, self.y, rect.w, self.h)));
            self.down.as_ref().map(|down| &**down)
        } else {
            None
        }
    }

    /// Grow the bin in the optimal direction to fit a rectangle
    fn grow(&mut self, rect: &Rect, max_w: i32, max_h: i32) -> Option<&BinNode> {
        let can_grow_down = rect.w <= self.w && (rect.h + self.h) <= max_h;
        let can_grow_right = rect.h <= self.h && (rect.w + self.w) <= max_w;

        if can_grow_right && (self.h >= (self.w + rect.w)) {
            self.grow_right(rect, max_w, max_h)
        } else if can_grow_down && (self.w >= (self.h + rect.h)) {
            self.grow_down(rect, max_w, max_h)
        } else if can_grow_right {
            self.grow_right(rect, max_w, max_h)
        } else if can_grow_down {
            self.grow_down(rect, max_w, max_h)
        } else {
            None
        }
    }
}
```

This Rust implementation closely follows the logic of the original C code, translating it into safe, idiomatic Rust without using any unsafe code or external dependencies. The `RectPacker` struct provides a `pack` method that attempts to pack rectangles into a bin of specified dimensions, using a binary tree algorithm for optimization.