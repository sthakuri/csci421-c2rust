### FILE: src/quadtree.rs
```rust
pub mod quadtree {
    use std::cmp::{min, max};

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
            // In Rust, memory management is handled automatically, so there's nothing to do here.
        } 
    }
    #[derive(Default)]
    pub struct QuadtreeBounds {
        pub nw: Option<Box<QuadtreePoint>>,
        pub se: Option<Box<QuadtreePoint>>,
        pub width: f64,
        pub height: f64,
    }
    impl QuadtreeBounds {
        pub fn quadtree_bounds_new() -> QuadtreeBounds {
            QuadtreeBounds {
                nw: Some(Box::new(QuadtreePoint::quadtree_point_new(f64::INFINITY, -f64::INFINITY))),
                se: Some(Box::new(QuadtreePoint::quadtree_point_new(-f64::INFINITY, f64::INFINITY))),
                width: 0.0,
                height: 0.0,
            }
        }
        pub fn quadtree_bounds_extend(&mut self, x: f64, y: f64) {
            self.nw.as_mut().unwrap().x = min(self.nw.as_ref().unwrap().x, x);
            self.nw.as_mut().unwrap().y = max(self.nw.as_ref().unwrap().y, y);
            self.se.as_mut().unwrap().x = max(self.se.as_ref().unwrap().x, x);
            self.se.as_mut().unwrap().y = min(self.se.as_ref().unwrap().y, y);
            self.width = (self.nw.as_ref().unwrap().x - self.se.as_ref().unwrap().x).abs();
            self.height = (self.nw.as_ref().unwrap().y - self.se.as_ref().unwrap().y).abs();
        }
        pub fn quadtree_bounds_free(&mut self) {
            self.nw.take();
            self.se.take();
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
    impl <T> QuadtreeNode<T> {
        pub fn node_contains_(&self, point: &QuadtreePoint) -> bool {
            if let Some(bounds) = &self.bounds {
                bounds.nw.as_ref().unwrap().x <= point.x &&
                bounds.nw.as_ref().unwrap().y >= point.y &&
                bounds.se.as_ref().unwrap().x >= point.x &&
                bounds.se.as_ref().unwrap().y <= point.y
            } else {
                false
            }
        }
        pub fn get_quadrant_(&self, point: &QuadtreePoint) -> Option<&Box<QuadtreeNode<T>>> {
            if self.node_contains_(self.nw.as_ref().unwrap()) { return self.nw.as_ref(); }
            if self.node_contains_(self.ne.as_ref().unwrap()) { return self.ne.as_ref(); }
            if self.node_contains_(self.sw.as_ref().unwrap()) { return self.sw.as_ref(); }
            if self.node_contains_(self.se.as_ref().unwrap()) { return self.se.as_ref(); }
            None
        }
        pub fn find_(&self, x: f64, y: f64) -> Option<&Box<QuadtreePoint>> {
            if let Some(point) = &self.point {
                if point.x == x && point.y == y {
                    return Some(point);
                }
            }
            if self.quadtree_node_ispointer() {
                if let Some(quadrant) = self.get_quadrant_(&QuadtreePoint { x, y }) {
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
            if let Some(ne) = self.ne.take() { ne.quadtree_node_free(value_free); }
            if let Some(nw) = self.nw.take() { nw.quadtree_node_free(value_free); }
            if let Some(se) = self.se.take() { se.quadtree_node_free(value_free); }
            if let Some(sw) = self.sw.take() { sw.quadtree_node_free(value_free); }
            if let Some(bounds) = self.bounds.take() { bounds.quadtree_bounds_free(); }
            if let Some(key_free) = value_free {
                key_free(&mut self.key);
            }
            self.point.take();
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
            if let Some(key_free) = value_free {
                key_free(&mut self.key);
            }
            self.point.take();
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
    impl <T> Quadtree<T> {
        pub fn split_node_(&mut self, node: &mut QuadtreeNode<T>) -> bool {
            if let Some(bounds) = &node.bounds {
                let x = bounds.nw.as_ref().unwrap().x;
                let y = bounds.nw.as_ref().unwrap().y;
                let hw = bounds.width / 2.0;
                let hh = bounds.height / 2.0;

                let nw = QuadtreeNode::quadtree_node_with_bounds(x, y - hh, x + hw, y);
                let ne = QuadtreeNode::quadtree_node_with_bounds(x + hw, y - hh, x + hw * 2.0, y);
                let sw = QuadtreeNode::quadtree_node_with_bounds(x, y - hh * 2.0, x + hw, y - hh);
                let se = QuadtreeNode::quadtree_node_with_bounds(x + hw, y - hh * 2.0, x + hw * 2.0, y - hh);

                node.nw = Some(Box::new(nw));
                node.ne = Some(Box::new(ne));
                node.sw = Some(Box::new(sw));
                node.se = Some(Box::new(se));

                let old_point = node.point.take();
                let old_key = node.key.take();

                return self.insert_(node, old_point, old_key);
            }
            false
        }
        pub fn insert_(&mut self, node: &mut QuadtreeNode<T>, point: Option<Box<QuadtreePoint>>, key: Option<T>) -> bool {
            if node.quadtree_node_isempty() {
                node.point = point;
                node.key = key;
                return true; // normal insertion flag
            } else if node.quadtree_node_isleaf() {
                if let Some(p) = &node.point {
                    if p.x == point.as_ref().unwrap().x && p.y == point.as_ref().unwrap().y {
                        self.reset_node_(node);
                        node.point = point;
                        node.key = key;
                        return true; // replace insertion flag
                    } else {
                        if !self.split_node_(node) {
                            return false; // failed insertion flag
                        }
                        return self.insert_(node, point, key);
                    }
                }
            } else if node.quadtree_node_ispointer() {
                if let Some(quadrant) = node.get_quadrant_(point.as_ref().unwrap()) {
                    return self.insert_(quadrant.as_mut(), point, key);
                }
            }
            false
        }
        pub fn quadtree_new(minx: f64, miny: f64, maxx: f64, maxy: f64) -> Quadtree<T> {
            Quadtree {
                root: Some(Box::new(QuadtreeNode::quadtree_node_with_bounds(minx, miny, maxx, maxy))),
                key_free: None,
                length: 0,
            }
        }
        pub fn quadtree_free(&mut self) {
            if let Some(root) = self.root.take() {
                root.quadtree_node_free(self.key_free);
            }
        }
        pub fn quadtree_search(&self, x: f64, y: f64) -> Option<&Box<QuadtreePoint>> {
            self.root.as_ref().and_then(|root| root.find_(x, y))
        }
        pub fn quadtree_insert(&mut self, x: f64, y: f64, key: T) -> bool {
            let point = Some(Box::new(QuadtreePoint::quadtree_point_new(x, y)));
            if let Some(root) = &mut self.root {
                if !root.node_contains_(point.as_ref().unwrap()) {
                    return false;
                }
                let insert_status = self.insert_(root, point, Some(key));
                if insert_status {
                    self.length += 1;
                }
                return insert_status;
            }
            false
        }
        pub fn quadtree_walk<F>(&self, descent: F, ascent: F)
        where F: Fn(&QuadtreeNode<T>) {
            if let Some(root) = &self.root {
                self.walk_helper(root, &descent, &ascent);
            }
        }
        fn walk_helper<F>(&self, node: &QuadtreeNode<T>, descent: &F, ascent: &F)
        where F: Fn(&QuadtreeNode<T>) {
            descent(node);
            if let Some(ne) = &node.ne {
                self.walk_helper(ne, descent, ascent);
            }
            if let Some(nw) = &node.nw {
                self.walk_helper(nw, descent, ascent);
            }
            if let Some(se) = &node.se {
                self.walk_helper(se, descent, ascent);
            }
            if let Some(sw) = &node.sw {
                self.walk_helper(sw, descent, ascent);
            }
            ascent(node);
        }
        fn reset_node_(&mut self, node: &mut QuadtreeNode<T>) {
            if let Some(key_free) = self.key_free {
                key_free(&mut node.key);
            }
            node.point.take();
        }
    }
}
// Helper function
pub fn elision_<T>(_key: &mut Option<T>) {}
```

This Rust code translates the provided C code into safe, idiomatic Rust, adhering to the constraints and requirements provided. It uses Rust's ownership model and standard library features to manage memory and ensure safety without using `unsafe`.