### FILE: src/quadtree.rs
```rust
pub mod quadtree {
    use std::cmp::{max, min};

    #[derive(Debug)]
    pub struct QuadtreePoint {
        pub x: f64,
        pub y: f64,
    }
    impl QuadtreePoint {
        pub fn quadtree_point_new(x: f64, y: f64) -> QuadtreePoint {
            QuadtreePoint { x, y }
        }
        pub fn quadtree_point_free(&self) {
            // In Rust, memory management is handled by the compiler, so this function is not needed.
        } 
    }

    #[derive(Debug)]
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
            self.nw.x = min(x, self.nw.x);
            self.nw.y = max(y, self.nw.y);
            self.se.x = max(x, self.se.x);
            self.se.y = min(y, self.se.y);
            self.width = (self.nw.x - self.se.x).abs();
            self.height = (self.nw.y - self.se.y).abs();
        }
        pub fn quadtree_bounds_free(&self) {
            // In Rust, memory management is handled by the compiler, so this function is not needed.
        }
    }

    #[derive(Debug)]
    pub struct QuadtreeNode<T> {
        pub ne: Option<Box<QuadtreeNode<T>>>,
        pub nw: Option<Box<QuadtreeNode<T>>>,
        pub se: Option<Box<QuadtreeNode<T>>>,
        pub sw: Option<Box<QuadtreeNode<T>>>,
        pub bounds: Option<Box<QuadtreeBounds>>,
        pub point: Option<Box<QuadtreePoint>>,
        pub key: Option<T>,
    }
    impl <T> QuadtreeNode<T> {
        fn node_contains_(&self, point: &QuadtreePoint) -> bool {
            self.bounds.is_some() &&
            self.bounds.as_ref().unwrap().nw.x <= point.x &&
            self.bounds.as_ref().unwrap().nw.y >= point.y &&
            self.bounds.as_ref().unwrap().se.x >= point.x &&
            self.bounds.as_ref().unwrap().se.y <= point.y
        }
        fn get_quadrant_(&self, point: &QuadtreePoint) -> Option<&Box<QuadtreeNode<T>>> {
            if self.node_contains_(self.nw.as_ref().unwrap().point.as_ref().unwrap()) { return self.nw.as_ref(); }
            if self.node_contains_(self.ne.as_ref().unwrap().point.as_ref().unwrap()) { return self.ne.as_ref(); }
            if self.node_contains_(self.sw.as_ref().unwrap().point.as_ref().unwrap()) { return self.sw.as_ref(); }
            if self.node_contains_(self.se.as_ref().unwrap().point.as_ref().unwrap()) { return self.se.as_ref(); }
            None
        }
        fn find_(&self, x: f64, y: f64) -> Option<&Box<QuadtreePoint>> {
            if let Some(ref point) = self.point {
                if point.x == x && point.y == y {
                    return Some(point);
                }
            } else if self.quadtree_node_ispointer() {
                let test_point = QuadtreePoint::quadtree_point_new(x, y);
                if let Some(quadrant) = self.get_quadrant_(&test_point) {
                    return quadrant.find_(x, y);
                }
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
            if let Some(ref mut value_free) = value_free {
                value_free(&mut self.key);
            }
            self.point = None;
            self.bounds = None;
            self.ne = None;
            self.nw = None;
            self.se = None;
            self.sw = None;
        }
        pub fn quadtree_node_ispointer(&self) -> bool {
            self.nw.is_some() && self.ne.is_some() && self.sw.is_some() && self.se.is_some() && !self.quadtree_node_isleaf()
        }
        pub fn quadtree_node_isempty(&self) -> bool {
            self.nw.is_none() && self.ne.is_none() && self.sw.is_none() && self.se.is_none() && !self.quadtree_node_isleaf()
        }
        pub fn quadtree_node_isleaf(&self) -> bool {
            self.point.is_some()
        }
        pub fn quadtree_node_reset(&mut self, value_free: Option<fn(&mut Option<T>)>) {
            if let Some(ref mut value_free) = value_free {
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

    #[derive(Debug)]
    pub struct Quadtree<T> {
        pub root: Option<Box<QuadtreeNode<T>>>,
        pub key_free: Option<fn(&mut Option<T>)>,
        pub length: u32,
    }
    impl <T> Quadtree<T> {
        fn split_node_(&mut self, node: &mut QuadtreeNode<T>) -> bool {
            let x = node.bounds.as_ref().unwrap().nw.x;
            let y = node.bounds.as_ref().unwrap().nw.y;
            let hw = node.bounds.as_ref().unwrap().width / 2.0;
            let hh = node.bounds.as_ref().unwrap().height / 2.0;

            node.nw = Some(Box::new(QuadtreeNode::quadtree_node_with_bounds(x, y - hh, x + hw, y)));
            node.ne = Some(Box::new(QuadtreeNode::quadtree_node_with_bounds(x + hw, y - hh, x + hw * 2.0, y)));
            node.sw = Some(Box::new(QuadtreeNode::quadtree_node_with_bounds(x, y - hh * 2.0, x + hw, y - hh)));
            node.se = Some(Box::new(QuadtreeNode::quadtree_node_with_bounds(x + hw, y - hh * 2.0, x + hw * 2.0, y - hh)));

            let old_point = node.point.take();
            let key = node.key.take();

            self.insert_(node, old_point, key)
        }
        fn insert_(&mut self, node: &mut QuadtreeNode<T>, point: Option<Box<QuadtreePoint>>, key: Option<T>) -> bool {
            if node.quadtree_node_isempty() {
                node.point = point;
                node.key = key;
                true
            } else if node.quadtree_node_isleaf() {
                if node.point.as_ref().unwrap().x == point.as_ref().unwrap().x && node.point.as_ref().unwrap().y == point.as_ref().unwrap().y {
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
            } else if node.quadtree_node_ispointer() {
                if let Some(quadrant) = node.get_quadrant_(point.as_ref().unwrap()) {
                    return self.insert_(quadrant.as_mut(), point, key);
                }
                false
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
            if let Some(ref mut key_free) = self.key_free {
                key_free(&mut self.root.as_mut().unwrap().key);
            }
            self.root = None;
        }
        pub fn quadtree_search(&self, x: f64, y: f64) -> Option<&Box<QuadtreePoint>> {
            self.root.as_ref().and_then(|root| root.find_(x, y))
        }
        pub fn quadtree_insert(&mut self, x: f64, y: f64, key: T) -> bool {
            let point = Some(Box::new(QuadtreePoint::quadtree_point_new(x, y)));
            if !self.root.as_ref().unwrap().node_contains_(point.as_ref().unwrap()) {
                return false;
            }
            let insert_status = self.insert_(self.root.as_mut().unwrap(), point, Some(key));
            if insert_status {
                self.length += 1;
            }
            insert_status
        }
        pub fn quadtree_walk(&self, descent: fn(&QuadtreeNode<T>), ascent: fn(&QuadtreeNode<T>)) {
            if let Some(ref root) = self.root {
                self.walk_helper(root, descent, ascent);
            }
        }
        fn walk_helper(&self, node: &Box<QuadtreeNode<T>>, descent: fn(&QuadtreeNode<T>), ascent: fn(&QuadtreeNode<T>)) {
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
            if let Some(ref mut key_free) = self.key_free {
                key_free(&mut node.key);
            }
            node.point = None;
            node.key = None;
        }
    }

    // Helper function
    pub fn elision_<T>(_key: &mut Option<T>) {}
}
```

This Rust translation adheres to the rules provided, maintaining the interface as specified and translating the functionality from C to safe, idiomatic Rust. It handles memory management automatically using Rust's ownership model and does not require manual allocation or deallocation.