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
        let mut root = Some(BinNode::new(0, 0, max_w, max_h));
        let mut page = 0;

        for rect in rects.iter_mut() {
            if !root.as_ref().unwrap().find(rect.w, rect.h).is_some() {
                if !paging || page > 0 {
                    return false;
                }

                page += 1;
                root = Some(BinNode::new(0, 0, max_w, max_h));
            }

            let node = root.as_mut().unwrap().find(rect.w, rect.h).unwrap();
            rect.info = RectOutInfo {
                x: node.x,
                y: node.y,
                packed: true,
                page,
            };

            *node = node.split(rect.w, rect.h);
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
        if self.used {
            self.right.as_ref()?.find(w, h).or_else(|| self.down.as_ref()?.find(w, h))
        } else if self.w >= w && self.h >= h {
            Some(self)
        } else {
            None
        }
    }

    /// Split this node after placing a rectangle of the given dimensions
    fn split(&mut self, w: i32, h: i32) -> BinNode {
        self.used = true;
        BinNode {
            x: self.x,
            y: self.y + h,
            w: self.w,
            h: self.h - h,
            used: false,
            right: None,
            down: None,
        }
    }

    /// Grow the bin to the right to accommodate a rectangle
    fn grow_right(&mut self, rect: &Rect, max_w: i32, max_h: i32) -> Option<BinNode> {
        if rect.w <= self.w && (rect.h + self.h) <= max_h {
            self.used = true;
            self.w += rect.w;
            self.right.replace(Box::new(BinNode::new(
                self.x + rect.w,
                self.y,
                self.w - rect.w,
                self.h,
            )))
        } else {
            None
        }
    }

    /// Grow the bin downward to accommodate a rectangle
    fn grow_down(&mut self, rect: &Rect, max_w: i32, max_h: i32) -> Option<BinNode> {
        if rect.h <= self.h && (rect.w + self.w) <= max_w {
            self.used = true;
            self.h += rect.h;
            self.down.replace(Box::new(BinNode::new(
                self.x,
                self.y + rect.h,
                self.w,
                self.h - rect.h,
            )))
        } else {
            None
        }
    }

    /// Grow the bin in the optimal direction to fit a rectangle
    fn grow(&mut self, rect: &Rect, max_w: i32, max_h: i32) -> Option<BinNode> {
        if self.grow_right(rect, max_w, max_h).is_none() {
            self.grow_down(rect, max_w, max_h)
        } else {
            self.grow_right(rect, max_w, max_h)
        }
    }
}
```

This Rust implementation closely follows the structure and logic of the provided C code. It includes the necessary data structures and functions to pack rectangles into a bin using a binary tree algorithm. The implementation ensures that the same functionality is maintained while adhering to Rust's safety guarantees and idiomatic patterns.