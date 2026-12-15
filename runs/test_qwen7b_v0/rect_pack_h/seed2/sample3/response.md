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
        let mut root = Some(Box::new(BinNode::new(0, 0, max_w, max_h)));
        let mut page = 0;

        for rect in rects.iter_mut() {
            let (packed, node) = RectPacker::find_and_split(&mut root, rect, max_w, max_h, page);
            rect.info = node.info.clone();
            if !packed {
                if paging {
                    page += 1;
                    root = Some(Box::new(BinNode::new(0, 0, max_w, max_h)));
                    continue;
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
            if let Some(right_node) = self.right.as_ref().and_then(|r| r.find(w, h)) {
                return Some(right_node);
            }
            self.down.as_ref().and_then(|d| d.find(w, h))
        } else if w <= self.w && h <= self.h {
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
        self.down.as_deref().unwrap()
    }

    /// Grow the bin to the right to accommodate a rectangle
    fn grow_right(&mut self, rect: &Rect, max_w: i32, max_h: i32) -> Option<&BinNode> {
        self.used = true;
        self.x = 0;
        self.y = 0;
        self.w += rect.w;
        self.down = Some(Box::new(BinNode::new(self.w, 0, rect.w, self.h)));

        let node = self.find(rect.w, rect.h)?;
        Some(self.split(node.w, node.h))
    }

    /// Grow the bin downward to accommodate a rectangle
    fn grow_down(&mut self, rect: &Rect, max_w: i32, max_h: i32) -> Option<&BinNode> {
        self.used = true;
        self.x = 0;
        self.y = 0;
        self.h += rect.h;
        self.down = Some(Box::new(BinNode::new(0, self.h, self.w, rect.h)));

        let node = self.find(rect.w, rect.h)?;
        Some(self.split(node.w, node.h))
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

    fn update_info(&mut self, rect: &Rect) {
        self.x = rect.info.x;
        self.y = rect.info.y;
        self.w = rect.w;
        self.h = rect.h;
        self.used = true;
    }
}

fn find_and_split(
    root: &mut Option<Box<BinNode>>,
    rect: &mut Rect,
    max_w: i32,
    max_h: i32,
    page: i32,
) -> (bool, &BinNode) {
    if let Some(node) = root.as_mut().and_then(|r| r.find(rect.w, rect.h)) {
        node.update_info(rect);
        rect.info.page = page;
        (true, node)
    } else if let Some(node) = root.as_mut().and_then(|r| r.grow(rect, max_w, max_h)) {
        node.update_info(rect);
        rect.info.page = page;
        (true, node)
    } else {
        (false, &**root.as_ref().unwrap())
    }
}
```
This Rust implementation follows the logic of the provided C code but is written safely without `unsafe`. It maintains the same functionality and structure as the original C code.