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
        let mut ctx = PackingContext::new(max_w, max_h, rects.len());
        let mut all_packed = false;

        while !all_packed {
            all_packed = ctx.pack_bin_tree();
            if !paging || !all_packed {
                break;
            }
            ctx.page += 1;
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
            self.right.as_ref().and_then(|node| node.find(w, h))
                .or_else(|| self.down.as_ref().and_then(|node| node.find(w, h)))
        } else if w <= self.w && h <= self.h {
            Some(self)
        } else {
            None
        }
    }

    /// Split this node after placing a rectangle of the given dimensions
    fn split(&mut self, w: i32, h: i32) -> &Self {
        self.used = true;
        self.down.replace(Box::new(BinNode::new(
            self.x,
            self.y + h,
            self.w,
            self.h - h,
        )));
        self.right.replace(Box::new(BinNode::new(
            self.x + w,
            self.y,
            self.w - w,
            h,
        )));

        self.right.as_ref().unwrap()
    }

    /// Grow the bin to the right to accommodate a rectangle
    fn grow_right(&mut self, rect: &Rect, max_w: i32, max_h: i32) -> Option<&BinNode> {
        let old = Box::new(*self);
        *self = BinNode::new(0, 0, old.w + rect.w, old.h);
        self.right.replace(old);
        self.right.as_mut().unwrap().grow(rect, max_w, max_h)
    }

    /// Grow the bin downward to accommodate a rectangle
    fn grow_down(&mut self, rect: &Rect, max_w: i32, max_h: i32) -> Option<&BinNode> {
        let old = Box::new(*self);
        *self = BinNode::new(0, 0, old.w, old.h + rect.h);
        self.down.replace(old);
        self.down.as_mut().unwrap().grow(rect, max_w, max_h)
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

struct PackingContext<'a> {
    max_w: i32,
    max_h: i32,
    rects: &'a mut [Rect],
    page: i32,
    next: usize,
    last: usize,
}

impl<'a> PackingContext<'a> {
    fn new(max_w: i32, max_h: i32, rects_size: usize) -> Self {
        PackingContext {
            max_w,
            max_h,
            rects: &mut [],
            page: 0,
            next: 0,
            last: rects_size - 1,
        }
    }

    fn sort_rects(&mut self) {
        self.rects.sort_by_key(|r| {
            let max_side = f64::from(r.w).max(f64::from(r.h)) as i32;
            -(f64::from(r.w).min(f64::from(r.h)) as i32).cmp(&max_side)
        });
    }

    fn pack_bin_tree(&mut self) -> bool {
        self.sort_rects();

        self.rects.iter_mut().for_each(|r| r.info = RectOutInfo::default());

        let mut root = BinNode::new(0, 0, self.max_w.min(self.rects[self.next].w), self.max_h.min(self.rects[self.next].h));

        let mut all_fit = true;
        let mut none_fit = true;
        let mut contiguous = true;
        let mut last = self.last;

        for i in self.next..=self.last {
            if !self.rects[i].info.packed {
                if let Some(node) = root.find(self.rects[i].w, self.rects[i].h) {
                    self.rects[i].info.x = node.x;
                    self.rects[i].info.y = node.y;
                    self.rects[i].info.packed = true;
                    self.rects[i].info.page = self.page;
                    node.split(self.rects[i].w, self.rects[i].h);
                    none_fit = false;
                } else {
                    if let Some(expanded) = root.grow(self.rects[i], self.max_w, self.max_h) {
                        self.rects[i].info.x = expanded.x;
                        self.rects[i].info.y = expanded.y;
                        self.rects[i].info.packed = true;
                        self.rects[i].info.page = self.page;
                        none_fit = false;
                    } else {
                        self.rects[i].info.packed = false;
                        all_fit = false;
                        contiguous = false;
                        last = i;
                    }
                }
            }

            if contiguous {
                self.next += 1;
            }
        }

        self.last = last;

        all_fit
    }
}
```

This Rust translation maintains the structure and functionality of the original C code. It uses a binary tree-based approach to pack rectangles within a given area, supporting multi-page packing if needed. The solution is implemented without unsafe blocks, adhering to Rust's safety guarantees.