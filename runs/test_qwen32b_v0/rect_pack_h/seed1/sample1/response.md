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
        if rects.is_empty() {
            return true;
        }

        rects.sort_by(|a, b| {
            let max_side_a = a.w.max(a.h);
            let max_side_b = b.w.max(b.h);
            let min_side_a = a.w.min(a.h);
            let min_side_b = b.w.min(b.h);

            match max_side_b.cmp(&max_side_a) {
                Ordering::Equal => min_side_b.cmp(&min_side_a),
                other => other,
            }
        });

        let mut ctx = PackContext {
            max_w,
            max_h,
            rects,
            page: 0,
            next: 0,
            last: rects.len() - 1,
        };

        let mut ok = false;
        let mut all_packed = false;

        for rect in &mut ctx.rects {
            rect.info = RectOutInfo::default();
        }

        while !ok {
            let res = pack_bin_tree(&mut ctx);
            ok = res.all_fit;
            all_packed = all_packed || ok;

            if !paging || res.none_fit {
                break;
            }

            ctx.page += 1;
        }

        all_packed
    }
}

/// Context for the packing process
struct PackContext<'a> {
    max_w: i32,
    max_h: i32,
    rects: &'a mut [Rect],
    page: i32,
    next: usize,
    last: usize,
}

/// Result of the packing process
struct PackResult {
    all_fit: bool,
    none_fit: bool,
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
            if let Some(right) = &self.right {
                if let Some(node) = right.find(w, h) {
                    return Some(node);
                }
            }
            if let Some(down) = &self.down {
                if let Some(node) = down.find(w, h) {
                    return Some(node);
                }
            }
            None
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
        self
    }

    /// Grow the bin to the right to accommodate a rectangle
    fn grow_right(&mut self, rect: &Rect, max_w: i32, max_h: i32) -> Option<&BinNode> {
        let old = BinNode {
            x: self.x,
            y: self.y,
            w: self.w,
            h: self.h,
            used: self.used,
            right: self.right.take(),
            down: self.down.take(),
        };

        self.used = true;
        self.x = 0;
        self.y = 0;
        self.w = old.w + rect.w;
        self.h = old.h;
        self.down = Some(Box::new(old));
        self.right = Some(Box::new(BinNode::new(old.w, 0, rect.w, old.h)));

        if let Some(node) = self.find(rect.w, rect.h) {
            Some(self.split(rect.w, rect.h))
        } else {
            None
        }
    }

    /// Grow the bin downward to accommodate a rectangle
    fn grow_down(&mut self, rect: &Rect, max_w: i32, max_h: i32) -> Option<&BinNode> {
        let old = BinNode {
            x: self.x,
            y: self.y,
            w: self.w,
            h: self.h,
            used: self.used,
            right: self.right.take(),
            down: self.down.take(),
        };

        self.used = true;
        self.x = 0;
        self.y = 0;
        self.w = old.w;
        self.h = old.h + rect.h;
        self.down = Some(Box::new(BinNode::new(0, old.h, old.w, rect.h)));
        self.right = Some(Box::new(old));

        if let Some(node) = self.find(rect.w, rect.h) {
            Some(self.split(rect.w, rect.h))
        } else {
            None
        }
    }

    /// Grow the bin in the optimal direction to fit a rectangle
    fn grow(&mut self, rect: &Rect, max_w: i32, max_h: i32) -> Option<&BinNode> {
        let can_grow_down = rect.w <= self.w && (rect.h + self.h) <= max_h;
        let can_grow_right = rect.h <= self.h && (rect.w + self.w) <= max_w;

        let should_grow_right = can_grow_right && self.h >= (self.w + rect.w);
        let should_grow_down = can_grow_down && self.w >= (self.h + rect.h);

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

/// Pack rectangles using a binary tree
fn pack_bin_tree(ctx: &mut PackContext) -> PackResult {
    let mut res = PackResult {
        all_fit: true,
        none_fit: true,
    };

    let root_w = ctx.rects[ctx.next].w;
    let root_h = ctx.rects[ctx.next].h;

    let mut root = BinNode::new(
        0,
        0,
        if root_w <= ctx.max_w { root_w } else { ctx.max_w },
        if root_h <= ctx.max_h { root_h } else { ctx.max_h },
    );

    let mut contiguous = true;
    let mut last = ctx.last;

    for i in ctx.next..=ctx.last {
        if !ctx.rects[i].info.packed {
            if let Some(node) = root.find(ctx.rects[i].w, ctx.rects[i].h) {
                ctx.rects[i].info.x = node.x;
                ctx.rects[i].info.y = node.y;
                ctx.rects[i].info.packed = true;
                ctx.rects[i].info.page = ctx.page;

                root.split(ctx.rects[i].w, ctx.rects[i].h);
                res.none_fit = false;
            } else {
                if let Some(expanded) = root.grow(&ctx.rects[i], ctx.max_w, ctx.max_h) {
                    ctx.rects[i].info.x = expanded.x;
                    ctx.rects[i].info.y = expanded.y;
                    ctx.rects[i].info.packed = true;
                    ctx.rects[i].info.page = ctx.page;
                    res.none_fit = false;
                } else {
                    ctx.rects[i].info.packed = false;
                    res.all_fit = false;
                    contiguous = false;
                    last = i;
                }
            }
        }

        if contiguous {
            ctx.next = i + 1;
        }
    }

    ctx.last = last;

    res
}
```