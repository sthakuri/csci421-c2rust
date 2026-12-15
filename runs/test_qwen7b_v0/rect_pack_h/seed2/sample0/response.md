```rust
use std::cmp::{max, min, Ordering};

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
        if rects.is_empty() {
            return true;
        }

        let mut sorted_rects = rects.iter().cloned().collect::<Vec<_>>();
        sorted_rects.sort_by(|r1, r2| {
            let diff = max(r2.w, r2.h).cmp(&max(r1.w, r1.h));
            if diff == Ordering::Equal {
                max(r1.w, r1.h).cmp(&min(r2.w, r2.h))
            } else {
                diff
            }
        });

        let mut root = BinNode::new(0, 0, max_w, max_h);
        let mut page = 0;

        for rect in sorted_rects {
            if let Some(node) = root.find(rect.w, rect.h) {
                rect.info = RectOutInfo {
                    x: node.x,
                    y: node.y,
                    packed: true,
                    page,
                };
                root.split(node, rect.w, rect.h);
            } else {
                let mut expanded = root.grow(&rect, max_w, max_h);
                while expanded.is_none() {
                    if !paging {
                        return false;
                    }
                    page += 1;
                    root = BinNode::new(0, 0, max_w, max_h);
                    expanded = root.grow(&rect, max_w, max_h);
                }
                rect.info = RectOutInfo {
                    x: expanded.as_ref().unwrap().x,
                    y: expanded.as_ref().unwrap().y,
                    packed: true,
                    page,
                };
                root.split(expanded.unwrap(), rect.w, rect.h);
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
        if self.used {
            self.right.as_deref()?.find(w, h).or_else(|| self.down.as_deref()?.find(w, h))
        } else if w <= self.w && h <= self.h {
            Some(self)
        } else {
            None
        }
    }

    /// Split this node after placing a rectangle of the given dimensions
    fn split(&mut self, node: &BinNode, w: i32, h: i32) {
        self.used = true;
        self.down.replace(Box::new(BinNode::new(
            node.x,
            node.y + h,
            self.w,
            self.h - h,
        )));
        self.right.replace(Box::new(BinNode::new(
            node.x + w,
            node.y,
            self.w - w,
            h,
        )));
    }

    /// Grow the bin to the right to accommodate a rectangle
    fn grow_right(&mut self, rect: &Rect, max_w: i32, max_h: i32) -> Option<&BinNode> {
        let new_root = Box::new(BinNode::new(
            0,
            0,
            self.w + rect.w,
            self.h,
        ));
        new_root.down.replace(self.take());
        new_root.right.replace(Some(Box::new(BinNode::new(
            self.w,
            0,
            rect.w,
            self.h,
        ))));
        if let Some(node) = new_root.find(rect.w, rect.h) {
            node.split(node, rect.w, rect.h);
            Some(node)
        } else {
            None
        }
    }

    /// Grow the bin downward to accommodate a rectangle
    fn grow_down(&mut self, rect: &Rect, max_w: i32, max_h: i32) -> Option<&BinNode> {
        let new_root = Box::new(BinNode::new(
            0,
            0,
            self.w,
            self.h + rect.h,
        ));
        new_root.down.replace(Some(Box::new(BinNode::new(
            0,
            self.h,
            self.w,
            rect.h,
        ))));
        new_root.right.replace(self.take());
        if let Some(node) = new_root.find(rect.w, rect.h) {
            node.split(node, rect.w, rect.h);
            Some(node)
        } else {
            None
        }
    }

    /// Grow the bin in the optimal direction to fit a rectangle
    fn grow(&mut self, rect: &Rect, max_w: i32, max_h: i32) -> Option<&BinNode> {
        let can_grow_down = rect.w <= self.w && (rect.h + self.h) <= max_h;
        let can_grow_right = rect.h <= self.h && (rect.w + self.w) <= max_w;

        let should_grow_right = can_grow_right && (self.h >= (self.w + rect.w));
        let should_grow_down = can_grow_down && (self.w >= (self.h + rect.h));

        if should_grow_right {
            self.grow_right(rect, max_w, max_h)
        } else if should_grow_down {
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
```rust
// FILE: src/examples/simple.rs

extern crate rect_pack;

use rect_pack::{Rect, RectPacker};

fn main() {
    let mut rects = vec![
        Rect::new(0, 0, 0),
        Rect::new(1, 0, 0),
        Rect::new(2, 0, 0),
        Rect::new(3, 0, 0),
        Rect::new(4, 0, 0),
        Rect::new(5, 0, 0),
        Rect::new(6, 0, 0),
        Rect::new(7, 0, 0),
        Rect::new(8, 0, 0),
        Rect::new(9, 0, 0),
    ];

    for i in 0..10 {
        rects[i] = Rect::new(i as i32, i as i32, i as i32);
    }

    if RectPacker::pack(512, 512, true, &mut rects) {
        println!("packed");
    } else {
        println!("unable to pack");
    }
}
```
```rust
// FILE: src/lib.rs

pub mod rect_pack;
pub mod examples;
```