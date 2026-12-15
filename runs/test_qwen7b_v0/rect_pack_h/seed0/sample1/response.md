### FILE: src/rect_pack.rs

```rust
use std::cmp::{Ord, Ordering};
use std::mem::swap;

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
        let mut sorted_rects = rects.to_vec();
        sorted_rects.sort_by(|a, b| {
            let diff = b.w.max(b.h).cmp(&a.w.max(a.h));
            if diff != Ordering::Equal {
                diff
            } else {
                b.w.min(b.h).cmp(&a.w.min(a.h))
            }
        });

        let mut root = BinNode::new(0, 0, max_w, max_h);
        let mut page = 0;
        let mut all_packed = true;

        for rect in &mut sorted_rects {
            if !root.place(rect, max_w, max_h) {
                if paging {
                    page += 1;
                    root = BinNode::new(0, 0, max_w, max_h);
                    if !root.place(rect, max_w, max_h) {
                        all_packed = false;
                        break;
                    }
                } else {
                    all_packed = false;
                    break;
                }
            }
        }

        for rect in rects.iter_mut() {
            swap(rect, &mut sorted_rects[(rect.id as usize)]);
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
            self.right.as_ref().and_then(|right| right.find(w, h))
                .or_else(|| self.down.as_ref().and_then(|down| down.find(w, h)))
        } else if self.w >= w && self.h >= h {
            Some(self)
        } else {
            None
        }
    }

    /// Split this node after placing a rectangle of the given dimensions
    fn split(&mut self, w: i32, h: i32) -> &Self {
        self.used = true;
        self.down = Some(Box::new(BinNode::new(self.x, self.y + h, self.w, self.h - h)));
        self.right = Some(Box::new(BinNode::new(self.x + w, self.y, self.w - w, h)));
        self
    }

    /// Grow the bin to the right to accommodate a rectangle
    fn grow_right(&mut self, rect: &Rect, max_w: i32, max_h: i32) -> Option<&BinNode> {
        let old = *self;
        *self = BinNode::new(0, 0, old.w + rect.w, old.h);
        self.down = Some(Box::new(old));
        self.right = Some(Box::new(BinNode::new(old.w, 0, rect.w, old.h)));

        if let Some(node) = self.find(rect.w, rect.h) {
            Some(node.split(rect.w, rect.h))
        } else {
            None
        }
    }

    /// Grow the bin downward to accommodate a rectangle
    fn grow_down(&mut self, rect: &Rect, max_w: i32, max_h: i32) -> Option<&BinNode> {
        let old = *self;
        *self = BinNode::new(0, 0, old.w, old.h + rect.h);
        self.down = Some(Box::new(old));
        self.right = Some(Box::new(BinNode::new(0, old.h, old.w, rect.h)));

        if let Some(node) = self.find(rect.w, rect.h) {
            Some(node.split(rect.w, rect.h))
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

    /// Place a rectangle in the tree
    fn place(&mut self, rect: &mut Rect, max_w: i32, max_h: i32) -> bool {
        if let Some(node) = self.find(rect.w, rect.h) {
            rect.info.x = node.x;
            rect.info.y = node.y;
            rect.info.packed = true;
            rect.info.page = 0;
            node.split(rect.w, rect.h);
            true
        } else if let Some(grown_node) = self.grow(rect, max_w, max_h) {
            rect.info.x = grown_node.x;
            rect.info.y = grown_node.y;
            rect.info.packed = true;
            rect.info.page = 0;
            true
        } else {
            false
        }
    }
}
```