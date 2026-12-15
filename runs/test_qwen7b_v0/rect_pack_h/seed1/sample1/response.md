### FILE: src/rect_pack.rs
```rust
use std::cmp::{Ordering, Reverse};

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
        Rect {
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
        let mut sorted_rects = rects.iter_mut().map(|r| (r.w, r.h, r)).collect::<Vec<_>>();
        sorted_rects.sort_by_key(|&(w, h, _)| Reverse(i32::max(w, h)));

        let mut root = BinNode::new(0, 0, max_w, max_h);
        let mut page = 0;

        for &(w, h, rect) in sorted_rects.iter() {
            if let Some(node) = root.find(w, h) {
                rect.info.x = node.x;
                rect.info.y = node.y;
                rect.info.packed = true;
                rect.info.page = page;
                root.split(w, h);
            } else if let Some(new_node) = root.grow(rect, max_w, max_h) {
                rect.info.x = new_node.x;
                rect.info.y = new_node.y;
                rect.info.packed = true;
                rect.info.page = page;
                root = *new_node;
            } else {
                if !paging {
                    return false;
                }
                page += 1;
                root = BinNode::new(0, 0, max_w, max_h);
                if let Some(node) = root.find(w, h) {
                    rect.info.x = node.x;
                    rect.info.y = node.y;
                    rect.info.packed = true;
                    rect.info.page = page;
                    root.split(w, h);
                } else if let Some(new_node) = root.grow(rect, max_w, max_h) {
                    rect.info.x = new_node.x;
                    rect.info.y = new_node.y;
                    rect.info.packed = true;
                    rect.info.page = page;
                    root = *new_node;
                } else {
                    return false;
                }
            }
        }

        true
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
        BinNode {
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
        if self.used || self.w < w || self.h < h {
            None
        } else if w <= self.w && h <= self.h {
            Some(self)
        } else {
            self.right.as_ref().and_then(|r| r.find(w, h)).or_else(|| self.down.as_ref().and_then(|d| d.find(w, h)))
        }
    }

    /// Split this node after placing a rectangle of the given dimensions
    fn split(&mut self, w: i32, h: i32) -> &Self {
        assert!(w <= self.w && h <= self.h);
        self.used = true;
        self.down = Some(Box::new(BinNode::new(self.x, self.y + h, self.w, self.h - h)));
        self.right = Some(Box::new(BinNode::new(self.x + w, self.y, self.w - w, h)));
        self
    }

    /// Grow the bin to the right to accommodate a rectangle
    fn grow_right(&mut self, rect: &Rect, max_w: i32, max_h: i32) -> Option<&BinNode> {
        let new_w = self.w + rect.w;
        if new_w > max_w {
            return None;
        }
        let new_root = Box::new(BinNode::new(0, 0, new_w, self.h));
        new_root.down = Some(std::mem::replace(&mut self.down, None));
        new_root.right = Some(Some(std::mem::replace(self, BinNode::new(self.x, self.y, rect.w, self.h))));
        Some(&*new_root)
    }

    /// Grow the bin downward to accommodate a rectangle
    fn grow_down(&mut self, rect: &Rect, max_w: i32, max_h: i32) -> Option<&BinNode> {
        let new_h = self.h + rect.h;
        if new_h > max_h {
            return None;
        }
        let new_root = Box::new(BinNode::new(0, 0, self.w, new_h));
        new_root.right = Some(std::mem::replace(&mut self.right, None));
        new_root.down = Some(Some(std::mem::replace(self, BinNode::new(self.x, self.y, self.w, rect.h))));
        Some(&*new_root)
    }

    /// Grow the bin in the optimal direction to fit a rectangle
    fn grow(&mut self, rect: &Rect, max_w: i32, max_h: i32) -> Option<&BinNode> {
        if let Some(grown) = self.grow_right(rect, max_w, max_h) {
            Some(grown)
        } else if let Some(grown) = self.grow_down(rect, max_w, max_h) {
            Some(grown)
        } else {
            None
        }
    }
}
```

This translation of the C code into Rust follows the rules provided. It maintains the same structure and functionality as the original C code but uses Rust's type system and idiomatic patterns to ensure safety and readability.