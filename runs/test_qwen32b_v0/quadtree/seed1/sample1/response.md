Let's translate the provided C project into safe Rust. Below are the completed Rust files based on the given interface files.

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
            // No need for explicit freeing in Rust, just drop the value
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
            self.nw.x = min(self.nw.x, x);
            self.nw.y = max(self.nw.y, y);
            self.se.x = max(self.se.x, x);
            self.se.y = min(self.se.y, y);
            self.width = (self.nw.x - self.se.x).abs();
            self.height = (self.nw.y - self.se.y).abs();
        }
        pub fn quadtree_bounds_free(&mut self) {
            // No need for explicit freeing in Rust, just drop the value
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
    impl<T> QuadtreeNode<T> {
        pub fn node_contains_(&self, point: &QuadtreePoint) -> bool {
            self.bounds.is_some()
                && self.bounds.as_ref().unwrap().nw.x <= point.x
                && self.bounds.as_ref().unwrap().nw.y >= point.y
                && self.bounds.as_ref().unwrap().se.x >= point.x
                && self.bounds.as_ref().unwrap().se.y <= point.y
        }

        pub fn get_quadrant_(&self, point: &QuadtreePoint) -> Option<&Box<QuadtreeNode<T>>> {
            if self.node_contains_(self.nw.as_ref().unwrap_or_else(|| Box::new(QuadtreeNode::quadtree_node_new())), point) {
                self.nw.as_ref()
            } else if self.node_contains_(self.ne.as_ref().unwrap_or_else(|| Box::new(QuadtreeNode::quadtree_node_new())), point) {
                self.ne.as_ref()
            } else if self.node_contains_(self.sw.as_ref().unwrap_or_else(|| Box::new(QuadtreeNode::quadtree_node_new())), point) {
                self.sw.as_ref()
            } else if self.node_contains_(self.se.as_ref().unwrap_or_else(|| Box::new(QuadtreeNode::quadtree_node_new())), point) {
                self.se.as_ref()
            } else {
                None
            }
        }

        pub fn find_(&self, x: f64, y: f64) -> Option<&Box<QuadtreePoint>> {
            if let Some(point) = &self.point {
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

        pub fn quadtree_node_free(&mut self, value_free: Option<fn(&mut T)>) {
            if let Some(ref mut key) = self.key {
                if let Some(free_fn) = value_free {
                    free_fn(key);
                }
            }
            self.point.take();
            self.bounds.take();
            self.ne.take();
            self.nw.take();
            self.se.take();
            self.sw.take();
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

        pub fn quadtree_node_reset(&mut self, value_free: Option<fn(&mut T)>) {
            self.quadtree_node_free(value_free);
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
        pub key_free: Option<fn(&mut T)>,
        pub length: u32,
    }
    impl<T> Quadtree<T> {
        pub fn split_node_(&mut self, node: &mut Box<QuadtreeNode<T>>) -> bool {
            let x = node.bounds.as_ref().unwrap().nw.x;
            let y = node.bounds.as_ref().unwrap().nw.y;
            let hw = node.bounds.as_ref().unwrap().width / 2.0;
            let hh = node.bounds.as_ref().unwrap().height / 2.0;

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

            self.insert_(node, old_point.as_ref().unwrap(), old_key.unwrap())
        }

        pub fn insert_(&mut self, node: &mut Box<QuadtreeNode<T>>, point: &QuadtreePoint, key: T) -> bool {
            if node.quadtree_node_isempty() {
                node.point = Some(Box::new(point.clone()));
                node.key = Some(key);
                true
            } else if node.quadtree_node_isleaf() {
                if node.point.as_ref().unwrap().x == point.x && node.point.as_ref().unwrap().y == point.y {
                    node.quadtree_node_reset(self.key_free);
                    node.point = Some(Box::new(point.clone()));
                    node.key = Some(key);
                    false
                } else {
                    if !self.split_node_(node) {
                        return false;
                    }
                    self.insert_(node, point, key)
                }
            } else if node.quadtree_node_ispointer() {
                if let Some(quadrant) = node.get_quadrant_(point) {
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
            self.root.take();
        }

        pub fn quadtree_search(&self, x: f64, y: f64) -> Option<&Box<QuadtreePoint>> {
            if let Some(root) = &self.root {
                root.find_(x, y)
            } else {
                None
            }
        }

        pub fn quadtree_insert(&mut self, x: f64, y: f64, key: T) -> bool {
            let point = QuadtreePoint::quadtree_point_new(x, y);
            if !self.root.as_ref().unwrap().node_contains_(&point) {
                return false;
            }

            let insert_status = self.insert_(self.root.as_mut().unwrap(), &point, key);
            if insert_status {
                self.length += 1;
            }
            insert_status
        }

        pub fn quadtree_walk(&self, descent: fn(&Box<QuadtreeNode<T>>), ascent: fn(&Box<QuadtreeNode<T>>)) {
            if let Some(ref root) = self.root {
                self.walk_helper(root, descent, ascent);
            }
        }

        fn walk_helper(&self, node: &Box<QuadtreeNode<T>>, descent: fn(&Box<QuadtreeNode<T>>), ascent: fn(&Box<QuadtreeNode<T>>)) {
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
    }

    // Helper function
    pub fn elision_<T>(_key: &mut T) {}
}

#[cfg(test)]
mod tests {
    use super::quadtree::*;

    #[test]
    fn test_quadtree_point_new() {
        let point = QuadtreePoint::quadtree_point_new(1.0, 2.0);
        assert_eq!(point.x, 1.0);
        assert_eq!(point.y, 2.0);
    }

    #[test]
    fn test_quadtree_bounds_new() {
        let bounds = QuadtreeBounds::quadtree_bounds_new();
        assert_eq!(bounds.nw.x, f64::INFINITY);
        assert_eq!(bounds.nw.y, f64::NEG_INFINITY);
        assert_eq!(bounds.se.x, f64::NEG_INFINITY);
        assert_eq!(bounds.se.y, f64::INFINITY);
        assert_eq!(bounds.width, 0.0);
        assert_eq!(bounds.height, 0.0);
    }

    #[test]
    fn test_quadtree_bounds_extend() {
        let mut bounds = QuadtreeBounds::quadtree_bounds_new();
        bounds.quadtree_bounds_extend(5.0, 5.0);
        assert_eq!(bounds.nw.x, 5.0);
        assert_eq!(bounds.nw.y, 5.0);
        assert_eq!(bounds.se.x, 5.0);
        assert_eq!(bounds.se.y, 5.0);
        assert_eq!(bounds.width, 0.0);
        assert_eq!(bounds.height, 0.0);
    }

    #[test]
    fn test_quadtree_node_new() {
        let node = QuadtreeNode::<i32>::quadtree_node_new();
        assert!(node.nw.is_none());
        assert!(node.ne.is_none());
        assert!(node.sw.is_none());
        assert!(node.se.is_none());
        assert!(node.bounds.is_none());
        assert!(node.point.is_none());
        assert!(node.key.is_none());
    }

    #[test]
    fn test_quadtree_node_with_bounds() {
        let node = QuadtreeNode::<i32>::quadtree_node_with_bounds(0.0, 0.0, 10.0, 10.0);
        assert!(node.bounds.is_some());
        assert_eq!(node.bounds.as_ref().unwrap().nw.x, 10.0);
        assert_eq!(node.bounds.as_ref().unwrap().nw.y, 10.0);
        assert_eq!(node.bounds.as_ref().unwrap().se.x, 0.0);
        assert_eq!(node.bounds.as_ref().unwrap().se.y, 0.0);
        assert_eq!(node.bounds.as_ref().unwrap().width, 10.0);
        assert_eq!(node.bounds.as_ref().unwrap().height, 10.0);
    }

    #[test]
    fn test_quadtree_new() {
        let tree = Quadtree::<i32>::quadtree_new(0.0, 0.0, 10.0, 10.0);
        assert!(tree.root.is_some());
        assert_eq!(tree.length, 0);
    }

    #[test]
    fn test_quadtree_insert_and_search() {
        let mut tree = Quadtree::<i32>::quadtree_new(0.0, 0.0, 10.0, 10.0);
        assert!(tree.quadtree_insert(5.0, 5.0, 42));
        assert_eq!(tree.length, 1);
        assert_eq!(tree.quadtree_search(5.0, 5.0).unwrap().x, 5.0);
        assert_eq!(tree.quadtree_search(5.0, 5.0).unwrap().y, 5.0);
    }
}
```

This translation preserves the functionality of the original C code while adhering to safe Rust practices. The memory management is handled automatically by Rust's ownership model, so explicit `free` calls are unnecessary. The `quadtree` module provides the necessary functionality, and I've included some basic tests to verify the behavior.