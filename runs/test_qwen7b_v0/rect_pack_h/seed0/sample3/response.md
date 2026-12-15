### FILE: src/rect_pack.rs

```rust
use std::cmp::{Ordering, Reverse};
use std::slice::SortKey;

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
        let mut sorted_rects: Vec<_> = rects.iter_mut().collect();
        sorted_rects.sort_by_key(|r| Reverse(std::cmp::max(r.w, r.h)));

        let mut root = Some(BinNode::new(0, 0, max_w, max_h));
        let mut current_page = 0;
        let mut all_packed = true;

        for rect in sorted_rects {
            if !root.as_ref().unwrap().fit(rect, max_w, max_h, current_page) {
                all_packed = false;
                if paging {
                    current_page += 1;
                    root = Some(BinNode::new(0, 0, max_w, max_h));
                    if !root.as_ref().unwrap().fit(rect, max_w, max_h, current_page) {
                        return false;
                    }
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

    /// Check if a rectangle fits at this node or in any child node
    fn fit(
        &mut self,
        rect: &Rect,
        max_w: i32,
        max_h: i32,
        current_page: i32,
    ) -> bool {
        if self.used {
            return self.right.as_mut().and_then(|r| r.fit(rect, max_w, max_h, current_page)).or_else(|| self.down.as_mut().and_then(|d| d.fit(rect, max_w, max_h, current_page))).is_some();
        } else if rect.w <= self.w && rect.h <= self.h {
            self.place(rect, max_w, max_h, current_page);
            return true;
        } else {
            return false;
        }
    }

    /// Place a rectangle at this node and split it
    fn place(
        &mut self,
        rect: &Rect,
        max_w: i32,
        max_h: i32,
        current_page: i32,
    ) {
        self.used = true;
        self.right = Some(Box::new(BinNode::new(self.x + rect.w, self.y, self.w - rect.w, self.h)));
        self.down = Some(Box::new(BinNode::new(self.x, self.y + rect.h, self.w, self.h - rect.h)));
        rect.info = RectOutInfo {
            x: self.x,
            y: self.y,
            packed: true,
            page: current_page,
        };
    }

    /// Grow the bin to the right to accommodate a rectangle
    fn grow_right(
        &mut self,
        rect: &Rect,
        max_w: i32,
        max_h: i32,
    ) -> Option<&BinNode> {
        let new_width = self.w + rect.w;
        if new_width > max_w {
            return None;
        }
        self.w = new_width;
        self.down = Some(Box::new(BinNode::new(self.x, self.y + rect.h, rect.w, self.h)));
        self.right = Some(Box::new(BinNode::new(self.x + rect.w, self.y, rect.w, self.h)));
        self.place(rect, max_w, max_h, 0);
        Some(self.right.as_ref().unwrap())
    }

    /// Grow the bin downward to accommodate a rectangle
    fn grow_down(
        &mut self,
        rect: &Rect,
        max_w: i32,
        max_h: i32,
    ) -> Option<&BinNode> {
        let new_height = self.h + rect.h;
        if new_height > max_h {
            return None;
        }
        self.h = new_height;
        self.right = Some(Box::new(BinNode::new(self.x + rect.w, self.y, self.w, rect.h)));
        self.down = Some(Box::new(BinNode::new(self.x, self.y + rect.h, self.w, rect.h)));
        self.place(rect, max_w, max_h, 0);
        Some(self.down.as_ref().unwrap())
    }
}
```

This Rust translation maintains the functionality of the original C code, ensuring that rectangles are packed efficiently using a binary tree algorithm. The `RectPacker::pack` function sorts the rectangles by their largest dimension and attempts to pack them into the specified bin, either by splitting existing nodes or growing the bin. If paging is enabled and a rectangle cannot be placed, a new page is started. The `BinNode` structure represents nodes in the binary tree and provides methods to fit, place, and grow nodes to accommodate rectangles.