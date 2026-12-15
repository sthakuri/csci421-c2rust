### FILE: src/quadtree.rs
```rust
pub mod quadtree {
    #[derive(Debug, Default)]
    pub struct QuadtreePoint {
        pub x: f64,
        pub y: f64,
    }
    impl QuadtreePoint {
        pub fn quadtree_point_new(x: f64, y: f64) -> Self {
            QuadtreePoint { x, y }
        }
        // No need for a free method as Rust handles memory management.
        pub fn quadtree_point_free(&self) {}
    }

    #[derive(Debug, Default)]
    pub struct QuadtreeBounds {
        pub nw: Box<QuadtreePoint>,
        pub se: Box<QuadtreePoint>,
        pub width: f64,
        pub height: f64,
    }
    impl QuadtreeBounds {
        pub fn quadtree_bounds_new() -> Self {
            QuadtreeBounds {
                nw: Box::new(QuadtreePoint {
                    x: f64::INFINITY,
                    y: -f64::INFINITY,
                }),
                se: Box::new(QuadtreePoint {
                    x: -f64::INFINITY,
                    y: f64::INFINITY,
                }),
                width: 0.0,
                height: 0.0,
            }
        }

        pub fn quadtree_bounds_extend(&mut self, x: f64, y: f64) {
            self.nw.x = self.nw.x.min(x);
            self.nw.y = self.nw.y.max(y);
            self.se.x = self.se.x.max(x);
            self.se.y = self.se.y.min(y);
            self.width = (self.nw.x - self.se.x).abs();
            self.height = (self.nw.y - self.se.y).abs();
        }

        // No need for a free method as Rust handles memory management.
        pub fn quadtree_bounds_free(&mut self) {}
    }

    #[derive(Debug, Default)]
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
                if let Some(ref nw) = self.nw {
                    if nw.node_contains_(point) {
                        return Some(nw);
                    }
                }
                if let Some(ref ne) = self.ne {
                    if ne.node_contains_(point) {
                        return Some(ne);
                    }
                }
                if let Some(ref sw) = self.sw {
                    if sw.node_contains_(point) {
                        return Some(sw);
                    }
                }
                if let Some(ref se) = self.se {
                    if se.node_contains_(point) {
                        return Some(se);
                    }
                }
            }
            None
        }

        pub fn find_(&self, x: f64, y: f64) -> Option<&Box<QuadtreePoint>> {
            if let Some(ref point) = self.point {
                if point.x == x && point.y == y {
                    return Some(point);
                }
            } else if self.quadtree_node_ispointer() {
                if let Some(quadrant) = self.get_quadrant_(&QuadtreePoint { x, y }) {
                    return quadrant.find_(x, y);
                }
            }
            None
        }

        pub fn quadtree_node_new() -> Self {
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

        pub fn quadtree_node_free(&mut self, mut value_free: Option<fn(&mut Option<T>)>) {
            if let Some(ref mut nw) = self.nw {
                nw.quadtree_node_free(value_free.clone());
            }
            if let Some(ref mut ne) = self.ne {
                ne.quadtree_node_free(value_free.clone());
            }
            if let Some(ref mut sw) = self.sw {
                sw.quadtree_node_free(value_free.clone());
            }
            if let Some(ref mut se) = self.se {
                se.quadtree_node_free(value_free.clone());
            }

            if let Some(ref mut bounds) = self.bounds {
                bounds.quadtree_bounds_free();
            }

            if let Some(ref mut key) = self.key {
                if let Some(f) = value_free.as_mut() {
                    f(&mut Some(key));
                }
            }
            self.point = None;
            self.key = None;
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

        pub fn quadtree_node_reset(&mut self, mut value_free: Option<fn(&mut Option<T>)>) {
            if let Some(ref mut key) = self.key {
                if let Some(f) = value_free.as_mut() {
                    f(&mut Some(key));
                }
            }
            self.point = None;
            self.key = None;
        }

        pub fn quadtree_node_with_bounds(minx: f64, miny: f64, maxx: f64, maxy: f64) -> Self {
            let mut node = QuadtreeNode::quadtree_node_new();
            node.bounds = Some(Box::new(QuadtreeBounds::quadtree_bounds_new()));
            node.bounds.as_mut().unwrap().quadtree_bounds_extend(maxx, maxy);
            node.bounds.as_mut().unwrap().quadtree_bounds_extend(minx, miny);
            node
        }
    }

    #[derive(Debug, Default)]
    pub struct Quadtree<T> {
        pub root: Option<Box<QuadtreeNode<T>>>,
        pub key_free: Option<fn(&mut Option<T>)>,
        pub length: u32,
    }

    impl<T> Quadtree<T> {
        fn split_node_(&mut self, node: &mut Box<QuadtreeNode<T>>) -> bool {
            let bounds = node.bounds.as_ref().unwrap();
            let x = bounds.nw.x;
            let y = bounds.nw.y;
            let hw = bounds.width / 2.0;
            let hh = bounds.height / 2.0;

            let mut nw = Box::new(QuadtreeNode::quadtree_node_with_bounds(x, y - hh, x + hw, y));
            let mut ne = Box::new(QuadtreeNode::quadtree_node_with_bounds(x + hw, y - hh, x + hw * 2.0, y));
            let mut sw = Box::new(QuadtreeNode::quadtree_node_with_bounds(x, y - hh * 2.0, x + hw, y - hh));
            let mut se = Box::new(QuadtreeNode::quadtree_node_with_bounds(x + hw, y - hh * 2.0, x + hw * 2.0, y - hh));

            node.nw = Some(nw);
            node.ne = Some(ne);
            node.sw = Some(sw);
            node.se = Some(se);

            let old_point = node.point.take();
            let old_key = node.key.take();

            self.insert_(node, old_point, old_key).unwrap_or(false)
        }

        fn insert_(&mut self, node: &mut Box<QuadtreeNode<T>>, point: Option<Box<QuadtreePoint>>, key: Option<T>) -> Option<bool> {
            if node.quadtree_node_isempty() {
                node.point = point;
                node.key = key;
                return Some(true); // normal insertion flag
            } else if node.quadtree_node_isleaf() {
                if let Some(ref p) = node.point {
                    if p.x == point.as_ref().unwrap().x && p.y == point.as_ref().unwrap().y {
                        self.reset_node_(node);
                        node.point = point;
                        node.key = key;
                        return Some(true); // replace insertion flag
                    } else {
                        if !self.split_node_(node) {
                            return Some(false); // failed insertion flag
                        }
                        return self.insert_(node, point, key);
                    }
                }
            } else if node.quadtree_node_ispointer() {
                if let Some(quadrant) = node.get_quadrant_(point.as_ref().unwrap()) {
                    return self.insert_(quadrant.as_mut(), point, key);
                }
            }
            Some(false)
        }

        pub fn quadtree_new(minx: f64, miny: f64, maxx: f64, maxy: f64) -> Self {
            let mut tree = Quadtree {
                root: Some(Box::new(QuadtreeNode::quadtree_node_with_bounds(minx, miny, maxx, maxy))),
                key_free: None,
                length: 0,
            };
            if tree.root.is_none() {
                return Quadtree::default();
            }
            tree
        }

        pub fn quadtree_free(&mut self) {
            if let Some(ref mut root) = self.root {
                root.quadtree_node_free(self.key_free.clone());
            }
            self.root = None;
            self.length = 0;
        }

        pub fn quadtree_search(&self, x: f64, y: f64) -> Option<&Box<QuadtreePoint>> {
            self.root.as_ref().and_then(|root| root.find_(x, y))
        }

        pub fn quadtree_insert(&mut self, x: f64, y: f64, key: T) -> bool {
            let point = Box::new(QuadtreePoint::quadtree_point_new(x, y));
            if let Some(ref root) = self.root {
                if !root.node_contains_(&point) {
                    return false;
                }
            }
            if self.insert_(self.root.as_mut().unwrap(), Some(point), Some(key)).unwrap_or(false) {
                self.length += 1;
                true
            } else {
                false
            }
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

        fn reset_node_(&mut self, node: &mut Box<QuadtreeNode<T>>) {
            if let Some(ref mut key) = node.key {
                if let Some(f) = self.key_free.as_mut() {
                    f(&mut Some(key));
                }
            }
            node.point = None;
            node.key = None;
        }
    }

    // Helper function
    pub fn elision_<T>(_: &mut Option<T>) {}
}
```

This Rust translation maintains the structure and logic of the original C project while adhering to Rust's ownership and memory management principles. It avoids unsafe code and uses idiomatic Rust constructs such as `Option` for pointers and `Box` for dynamic allocation.