Let's translate the C project into safe, idiomatic Rust. We'll start with the `quadtree.rs` file, implementing each method step by step according to the C code.

### FILE: src/quadtree.rs
```rust
pub mod quadtree {
    use std::f64;

    #[derive(Default)]
    pub struct QuadtreePoint {
        pub x: f64,
        pub y: f64,
    }
    impl QuadtreePoint {
        pub fn quadtree_point_new(x: f64, y: f64) -> QuadtreePoint {
            QuadtreePoint { x, y }
        }
        pub fn quadtree_point_free(&self) {
            // In Rust, memory is managed automatically, so this is a no-op.
        }
    }

    #[derive(Default)]
    pub struct QuadtreeBounds {
        pub nw: Box<QuadtreePoint>,
        pub se: Box<QuadtreePoint>,
        pub width: f64,
        pub height: f64,
    }
    impl QuadtreeBounds {
        pub fn quadtree_bounds_new() -> QuadtreeBounds {
            QuadtreeBounds {
                nw: Box::new(QuadtreePoint::quadtree_point_new(f64::INFINITY, f64::NEG_INFINITY)),
                se: Box::new(QuadtreePoint::quadtree_point_new(f64::NEG_INFINITY, f64::INFINITY)),
                width: 0.0,
                height: 0.0,
            }
        }

        pub fn quadtree_bounds_extend(&mut self, x: f64, y: f64) {
            self.nw.x = x.min(self.nw.x);
            self.nw.y = y.max(self.nw.y);
            self.se.x = x.max(self.se.x);
            self.se.y = y.min(self.se.y);
            self.width = (self.nw.x - self.se.x).abs();
            self.height = (self.nw.y - self.se.y).abs();
        }

        pub fn quadtree_bounds_free(&mut self) {
            // In Rust, memory is managed automatically, so this is a no-op.
        }
    }

    #[derive(Default)]
    pub struct QuadtreeNode<T> {
        pub ne: Option<Box<QuadtreeNode<T>>>,
        pub nw: Option<Box<QuadtreeNode<T>>>,
        pub se: Option<Box<QuadtreeNode<T>>>,
        pub sw: Option<Box<QuadtreeNode<T>>>,
        pub bounds: Option<Box<QuadtreeBounds>>,
        pub point: Option<Box<QuadtreePoint>>,
        pub key: Option<T>,
    }

    impl<T> QuadtreeNode<T> {
        pub fn node_contains_(&self, point: &QuadtreePoint) -> bool {
            if let Some(bounds) = &self.bounds {
                bounds.nw.x <= point.x
                    && bounds.nw.y >= point.y
                    && bounds.se.x >= point.x
                    && bounds.se.y <= point.y
            } else {
                false
            }
        }

        pub fn get_quadrant_(&self, point: &QuadtreePoint) -> Option<&Box<QuadtreeNode<T>>> {
            if self.node_contains_(point) {
                None
            } else {
                if self.nw.as_ref().map_or(false, |nw| nw.node_contains_(point)) {
                    self.nw.as_ref()
                } else if self.ne.as_ref().map_or(false, |ne| ne.node_contains_(point)) {
                    self.ne.as_ref()
                } else if self.sw.as_ref().map_or(false, |sw| sw.node_contains_(point)) {
                    self.sw.as_ref()
                } else if self.se.as_ref().map_or(false, |se| se.node_contains_(point)) {
                    self.se.as_ref()
                } else {
                    None
                }
            }
        }

        pub fn find_(&self, x: f64, y: f64) -> Option<&Box<QuadtreePoint>> {
            if let Some(point) = &self.point {
                if point.x == x && point.y == y {
                    return Some(point);
                }
            } else if let Some(quadrant) = self.get_quadrant_(&QuadtreePoint { x, y }) {
                return quadrant.find_(x, y);
            }
            None
        }

        pub fn quadtree_node_new() -> QuadtreeNode<T> {
            QuadtreeNode {
                ne: None,
                nw: None,
                se: None,
                sw: None,
                bounds: None,
                point: None,
                key: None,
            }
        }

        pub fn quadtree_node_free(&mut self, value_free: Option<fn(&mut Option<T>)>) {
            if let Some(value_free) = value_free {
                value_free(&mut self.key);
            }
            self.point = None;
            self.bounds = None;
            self.nw = None;
            self.ne = None;
            self.sw = None;
            self.se = None;
        }

        pub fn quadtree_node_ispointer(&self) -> bool {
            self.nw.is_some()
                && self.ne.is_some()
                && self.sw.is_some()
                && self.se.is_some()
                && !self.quadtree_node_isleaf()
        }

        pub fn quadtree_node_isempty(&self) -> bool {
            self.nw.is_none()
                && self.ne.is_none()
                && self.sw.is_none()
                && self.se.is_none()
                && !self.quadtree_node_isleaf()
        }

        pub fn quadtree_node_isleaf(&self) -> bool {
            self.point.is_some()
        }

        pub fn quadtree_node_reset(&mut self, value_free: Option<fn(&mut Option<T>)>) {
            if let Some(value_free) = value_free {
                value_free(&mut self.key);
            }
            self.point = None;
            self.key = None;
        }

        pub fn quadtree_node_with_bounds(minx: f64, miny: f64, maxx: f64, maxy: f64) -> QuadtreeNode<T> {
            let mut node = QuadtreeNode::quadtree_node_new();
            node.bounds = Some(Box::new(QuadtreeBounds::quadtree_bounds_new()));
            node.bounds.as_mut().unwrap().quadtree_bounds_extend(maxx, maxy);
            node.bounds.as_mut().unwrap().quadtree_bounds_extend(minx, miny);
            node
        }
    }

    #[derive(Default)]
    pub struct Quadtree<T> {
        pub root: Option<Box<QuadtreeNode<T>>>,
        pub key_free: Option<fn(&mut Option<T>)>,
        pub length: u32,
    }

    impl<T> Quadtree<T> {
        pub fn split_node_(&mut self, node: &mut QuadtreeNode<T>) -> bool {
            if node.bounds.is_none() {
                return false;
            }
            let bounds = node.bounds.as_ref().unwrap();
            let x = bounds.nw.x;
            let y = bounds.nw.y;
            let hw = bounds.width / 2.0;
            let hh = bounds.height / 2.0;

            node.nw = Some(Box::new(QuadtreeNode::quadtree_node_with_bounds(x, y - hh, x + hw, y)));
            node.ne = Some(Box::new(QuadtreeNode::quadtree_node_with_bounds(x + hw, y - hh, x + hw * 2.0, y)));
            node.sw = Some(Box::new(QuadtreeNode::quadtree_node_with_bounds(x, y - hh * 2.0, x + hw, y - hh)));
            node.se = Some(Box::new(QuadtreeNode::quadtree_node_with_bounds(x + hw, y - hh * 2.0, x + hw * 2.0, y - hh)));

            let old_point = node.point.take();
            let old_key = node.key.take();

            self.insert_(node, old_point, old_key)
        }

        pub fn insert_(&mut self, node: &mut QuadtreeNode<T>, point: Option<Box<QuadtreePoint>>, key: Option<T>) -> bool {
            if node.quadtree_node_isempty() {
                node.point = point;
                node.key = key;
                true
            } else if node.quadtree_node_isleaf() {
                if let Some(ref p) = node.point {
                    if p.x == point.as_ref().unwrap().x && p.y == point.as_ref().unwrap().y {
                        self.reset_node_(node);
                        node.point = point;
                        node.key = key;
                        true
                    } else {
                        if !self.split_node_(node) {
                            false
                        } else {
                            self.insert_(node, point, key)
                        }
                    }
                } else {
                    false
                }
            } else if node.quadtree_node_ispointer() {
                if let Some(quadrant) = node.get_quadrant_(point.as_ref().unwrap()) {
                    self.insert_(quadrant.as_mut(), point, key)
                } else {
                    false
                }
            } else {
                false
            }
        }

        pub fn quadtree_new(minx: f64, miny: f64, maxx: f64, maxy: f64) -> Quadtree<T> {
            Quadtree {
                root: Some(Box::new(QuadtreeNode::quadtree_node_with_bounds(minx, miny, maxx, maxy))),
                key_free: None,
                length: 0,
            }
        }

        pub fn quadtree_free(&mut self) {
            if let Some(ref mut root) = self.root {
                root.quadtree_node_free(self.key_free);
            }
            self.root = None;
        }

        pub fn quadtree_search(&self, x: f64, y: f64) -> Option<&Box<QuadtreePoint>> {
            self.root.as_ref().and_then(|root| root.find_(x, y))
        }

        pub fn quadtree_insert(&mut self, x: f64, y: f64, key: T) -> bool {
            let point = QuadtreePoint::quadtree_point_new(x, y);
            if let Some(ref root) = self.root {
                if !root.node_contains_(&point) {
                    return false;
                }
            } else {
                return false;
            }

            if self.insert_(self.root.as_mut().unwrap(), Some(Box::new(point)), Some(key)) {
                self.length += 1;
                true
            } else {
                false
            }
        }

        pub fn quadtree_walk<F1, F2>(&self, descent: F1, ascent: F2)
        where
            F1: Fn(&QuadtreeNode<T>),
            F2: Fn(&QuadtreeNode<T>),
        {
            if let Some(ref root) = self.root {
                self.walk_helper(root, &descent, &ascent);
            }
        }

        fn walk_helper<F1, F2>(&self, node: &QuadtreeNode<T>, descent: &F1, ascent: &F2)
        where
            F1: Fn(&QuadtreeNode<T>),
            F2: Fn(&QuadtreeNode<T>),
        {
            descent(node);
            if let Some(ref nw) = node.nw {
                self.walk_helper(nw, descent, ascent);
            }
            if let Some(ref ne) = node.ne {
                self.walk_helper(ne, descent, ascent);
            }
            if let Some(ref sw) = node.sw {
                self.walk_helper(sw, descent, ascent);
            }
            if let Some(ref se) = node.se {
                self.walk_helper(se, descent, ascent);
            }
            ascent(node);
        }

        fn reset_node_(&mut self, node: &mut QuadtreeNode<T>) {
            if let Some(key_free) = self.key_free {
                key_free(&mut node.key);
            }
            node.point = None;
            node.key = None;
        }
    }

    pub fn elision_<T>(_: &mut Option<T>) {}
}
```

This Rust translation maintains the structure and logic of the original C code while adhering to Rust's safety and idioms. It uses `Box` for heap allocation and `Option` for optional values, ensuring that memory management is handled safely by Rust's ownership model.