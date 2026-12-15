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
        let mut ctx = PackingContext {
            max_width: max_w,
            max_height: max_h,
            rects,
            current_page: 0,
            next_index: 0,
            last_index: rects.len() - 1,
        };

        rects.sort_by_key(|r| Reverse(r.w.max(r.h)));

        loop {
            let result = pack_bin_tree(&mut ctx);
            if result.all_fits {
                return true;
            }
            if !paging || result.no_fits {
                return false;
            }
            ctx.current_page += 1;
        }
    }
}

struct PackingContext<'a> {
    max_width: i32,
    max_height: i32,
    rects: &'a mut [Rect],
    current_page: i32,
    next_index: usize,
    last_index: usize,
}

fn pack_bin_tree(ctx: &mut PackingContext) -> PackResult {
    let mut result = PackResult {
        all_fits: true,
        no_fits: true,
    };

    let root = Some(Box::new(BinNode::new(0, 0, ctx.max_width, ctx.max_height)));
    let mut stack = vec![root.as_ref().unwrap()];
    let mut remaining_rects = &ctx.rects[ctx.next_index..=ctx.last_index];

    while let Some(node) = stack.pop() {
        for rect in remaining_rects.iter_mut() {
            if rect.info.packed {
                continue;
            }

            if let Some(fitting_node) = node.find(rect.w, rect.h) {
                rect.info = RectOutInfo {
                    x: fitting_node.x,
                    y: fitting_node.y,
                    packed: true,
                    page: ctx.current_page,
                };
                remaining_rects = &remaining_rects[1..];
                result.no_fits = false;

                let split_node = fitting_node.split(rect.w, rect.h);
                stack.push(split_node);
                break;
            } else {
                if let Some(growing_node) = node.grow(rect, ctx.max_width, ctx.max_height) {
                    remaining_rects = &remaining_rects[1..];
                    result.no_fits = false;

                    let split_node = growing_node.split(rect.w, rect.h);
                    stack.push(split_node);
                    break;
                } else {
                    rect.info.packed = false;
                    result.all_fits = false;
                }
            }
        }
    }

    result
}

struct PackResult {
    all_fits: bool,
    no_fits: bool,
}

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
            self.right.and_then(|right| right.find(w, h)).or_else(|| self.down.as_ref().and_then(|down| down.find(w, h)))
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
        let old = Box::new(*self);
        self.used = true;
        self.x = 0;
        self.y = 0;
        self.w = old.w + rect.w;
        self.h = old.h;
        self.down = Some(old);
        self.right = Some(Box::new(BinNode::new(old.w, 0, rect.w, old.h)));

        self.find(rect.w, rect.h).map(|node| node.split(rect.w, rect.h))
    }

    /// Grow the bin downward to accommodate a rectangle
    fn grow_down(&mut self, rect: &Rect, max_w: i32, max_h: i32) -> Option<&BinNode> {
        let old = Box::new(*self);
        self.used = true;
        self.x = 0;
        self.y = 0;
        self.w = old.w;
        self.h = old.h + rect.h;
        self.down = Some(Box::new(BinNode::new(0, old.h, old.w, rect.h)));
        self.right = Some(old);

        self.find(rect.w, rect.h).map(|node| node.split(rect.w, rect.h))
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