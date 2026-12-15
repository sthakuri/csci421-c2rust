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
        let mut next_index = 0;
        let mut last_index = rects.len().saturating_sub(1);
        let mut page = 0;

        while next_index <= last_index {
            let sorted_rects = {
                let mut temp_vec = rects[next_index..=last_index].to_vec();
                temp_vec.sort_by(|a, b| {
                    let diff = (a.w.max(a.h) - b.w.max(b.h)).then_with(|| a.w.min(a.h) - b.w.min(b.h));
                    diff.cmp(&0)
                });
                temp_vec
            };

            for rect in sorted_rects {
                if let Some(node) = root.as_mut().and_then(|root| root.find(rect.w, rect.h)) {
                    rect.info = RectOutInfo {
                        x: node.x,
                        y: node.y,
                        packed: true,
                        page,
                    };
                    root.as_mut().unwrap().split(rect.w, rect.h);
                } else if let Some(new_node) = root.as_mut().and_then(|root| root.grow(rect, max_w, max_h)) {
                    rect.info = RectOutInfo {
                        x: new_node.x,
                        y: new_node.y,
                        packed: true,
                        page,
                    };
                } else {
                    rect.info.packed = false;
                    return false;
                }
            }

            if !paging {
                break;
            }

            page += 1;
            root = Some(Box::new(BinNode::new(0, 0, max_w, max_h)));
            next_index = 0;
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
            self.right.and_then(|r| r.find(w, h)).or_else(|| self.down.as_ref().and_then(|d| d.find(w, h)))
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
        self.down.as_ref().unwrap()
    }

    /// Grow the bin to the right to accommodate a rectangle
    fn grow_right(&mut self, rect: &Rect, max_w: i32, max_h: i32) -> Option<&BinNode> {
        let new_width = self.w + rect.w;
        let new_height = self.h;

        if new_width > max_w {
            return None;
        }

        self.w = new_width;
        self.down = Some(Box::new(BinNode::new(0, self.h, self.w, new_height)));
        self.right = Some(Box::new(BinNode::new(self.w, 0, rect.w, new_height)));

        self.down.as_mut().and_then(|d| d.split(rect.w, rect.h))
    }

    /// Grow the bin downward to accommodate a rectangle
    fn grow_down(&mut self, rect: &Rect, max_w: i32, max_h: i32) -> Option<&BinNode> {
        let new_width = self.w;
        let new_height = self.h + rect.h;

        if new_height > max_h {
            return None;
        }

        self.h = new_height;
        self.down = Some(Box::new(BinNode::new(0, self.h, new_width, rect.h)));
        self.right = Some(Box::new(BinNode::new(0, 0, new_width, self.h)));

        self.right.as_mut().and_then(|r| r.split(rect.w, rect.h))
    }

    /// Grow the bin in the optimal direction to fit a rectangle
    fn grow(&mut self, rect: &Rect, max_w: i32, max_h: i32) -> Option<&BinNode> {
        if let Some(grown) = self.grow_right(rect, max_w, max_h) {
            return Some(grown);
        } else if let Some(grown) = self.grow_down(rect, max_w, max_h) {
            return Some(grown);
        }

        None
    }
}
```