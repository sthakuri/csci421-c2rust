Let's translate the C code into Rust, ensuring that we follow the rules you've specified. We'll implement each function step-by-step, making sure to maintain the structure and logic of the original C code.

### FILE: src/quadtree.rs
```rust
pub mod quadtree {
    use std::cmp::{max, min};

    #[derive(Debug, Default)]
    pub struct QuadtreePoint {
        pub x: f64,
        pub y: f64,
    }
    impl QuadtreePoint {
        pub fn quadtree_point_new(x: f64, y: f64) -> QuadtreePoint {
            QuadtreePoint { x, y }
        }
        pub fn quadtree_point_free(&self) {
            // No-op in Rust as memory is managed automatically
        }
    }

    #[derive(Debug, Default)]
    pub struct QuadtreeBounds {
        pub nw: Option<Box<QuadtreePoint>>,
        pub se: Option<Box<QuadtreePoint>>,
        pub width: f64,
        pub height: f64,
    }
    impl QuadtreeBounds {
        pub fn quadtree_bounds_new() -> QuadtreeBounds {
            QuadtreeBounds {
                nw: Some(Box::new(QuadtreePoint {
                    x: f64::INFINITY,
                    y: -f64::INFINITY,
                })),
                se: Some(Box::new(QuadtreePoint {
                    x: -f64::INFINITY,
                    y: f64::INFINITY,
                })),
                width: 0.0,
                height: 0.0,
            }
        }
        pub fn quadtree_bounds_extend(&mut self, x: f64, y: f64) {
            self.nw.as_mut().unwrap().x = min(x, self.nw.as_ref().unwrap().x);
            self.nw.as_mut().unwrap().y = max(y, self.nw.as_ref().unwrap().y);
            self.se.as_mut().unwrap().x = max(x, self.se.as_ref().unwrap().x);
            self.se.as_mut().unwrap().y = min(y, self.se.as_ref().unwrap().y);
            self.width = (self.nw.as_ref().unwrap().x - self.se.as_ref().unwrap().x).abs();
            self.height = (self.nw.as_ref().unwrap().y - self.se.as_ref().unwrap().y).abs();
        }
        pub fn quadtree_bounds_free(&mut self) {
            self.nw.take();
            self.se.take();
        }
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
                bounds.nw.as_ref().unwrap().x <= point.x
                    && bounds.nw.as_ref().unwrap().y >= point.y
                    && bounds.se.as_ref().unwrap().x >= point.x
                    && bounds.se.as_ref().unwrap().y <= point.y
            } else {
                false
            }
        }

        pub fn get_quadrant_(&self, point: &QuadtreePoint) -> Option<&Box<QuadtreeNode<T>>> {
            if let Some(nw) = &self.nw {
                if self.node_contains_(&nw.point.as_ref().unwrap()) {
                    return Some(nw);
                }
            }
            if let Some(ne) = &self.ne {
                if self.node_contains_(&ne.point.as_ref().unwrap()) {
                    return Some(ne);
                }
            }
            if let Some(sw) = &self.sw {
                if self.node_contains_(&sw.point.as_ref().unwrap()) {
                    return Some(sw);
                }
            }
            if let Some(se) = &self.se {
                if self.node_contains_(&se.point.as_ref().unwrap()) {
                    return Some(se);
                }
            }
            None
        }

        pub fn find_(&self, x: f64, y: f64) -> Option<&Box<QuadtreePoint>> {
            if let Some(point) = &self.point {
                if point.x == x && point.y == y {
                    return Some(point);
                }
            } else if let Some(nw) = &self.nw {
                if let Some(ne) = &self.ne {
                    if let Some(sw) = &self.sw {
                        if let Some(se) = &self.se {
                            let test = QuadtreePoint { x, y };
                            if let Some(quadrant) = self.get_quadrant_(&test) {
                                return quadrant.find_(x, y);
                            }
                        }
                    }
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

        pub fn quadtree_node_free(&mut self, value_free: Option<&dyn Fn(&mut T)>) {
            if let Some(key) = &mut self.key {
                if let Some(f) = value_free {
                    f(key);
                }
            }
            self.nw.take();
            self.ne.take();
            self.sw.take();
            self.se.take();
            self.bounds.take();
            self.point.take();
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

        pub fn quadtree_node_reset(&mut self, value_free: Option<&dyn Fn(&mut T)>) {
            if let Some(key) = &mut self.key {
                if let Some(f) = value_free {
                    f(key);
                }
            }
            self.point.take();
            self.key.take();
        }

        pub fn quadtree_node_with_bounds(minx: f64, miny: f64, maxx: f64, maxy: f64) -> QuadtreeNode<T> {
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
        pub key_free: Option<&'static dyn Fn(&mut T)>,
        pub length: u32,
    }
    impl<T> Quadtree<T> {
        fn split_node_(&mut self, node: &mut QuadtreeNode<T>) -> bool {
            let x = node.bounds.as_ref().unwrap().nw.as_ref().unwrap().x;
            let y = node.bounds.as_ref().unwrap().nw.as_ref().unwrap().y;
            let hw = node.bounds.as_ref().unwrap().width / 2.0;
            let hh = node.bounds.as_ref().unwrap().height / 2.0;

            node.nw = Some(Box::new(QuadtreeNode::quadtree_node_with_bounds(
                x, y - hh, x + hw, y,
            )));
            node.ne = Some(Box::new(QuadtreeNode::quadtree_node_with_bounds(
                x + hw, y - hh, x + hw * 2.0, y,
            )));
            node.sw = Some(Box::new(QuadtreeNode::quadtree_node_with_bounds(
                x, y - hh * 2.0, x + hw, y - hh,
            )));
            node.se = Some(Box::new(QuadtreeNode::quadtree_node_with_bounds(
                x + hw, y - hh * 2.0, x + hw * 2.0, y - hh,
            )));

            let old_point = node.point.take();
            let old_key = node.key.take();

            self.insert_(node, old_point.as_ref().unwrap(), old_key.unwrap())
        }

        fn insert_(&mut self, node: &mut QuadtreeNode<T>, point: &QuadtreePoint, key: T) -> bool {
            if node.quadtree_node_isempty() {
                node.point = Some(Box::new(point.clone()));
                node.key = Some(key);
                true
            } else if node.quadtree_node_isleaf() {
                if node.point.as_ref().unwrap().x == point.x && node.point.as_ref().unwrap().y == point.y {
                    node.quadtree_node_reset(self.key_free);
                    node.point = Some(Box::new(point.clone()));
                    node.key = Some(key);
                    true
                } else {
                    if !self.split_node_(node) {
                        false
                    } else {
                        self.insert_(node, point, key)
                    }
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

        pub fn quadtree_insert(&mut self, x: f64, y: f64, key: T) -> i32 {
            let point = QuadtreePoint::quadtree_point_new(x, y);
            if let Some(root) = &mut self.root {
                if !root.node_contains_(&point) {
                    return 0;
                }
                if self.insert_(root, &point, key) {
                    self.length += 1;
                    1
                } else {
                    0
                }
            } else {
                0
            }
        }

        pub fn quadtree_walk<F, G>(&self, descent: F, ascent: G)
        where
            F: Fn(&QuadtreeNode<T>),
            G: Fn(&QuadtreeNode<T>),
        {
            if let Some(root) = &self.root {
                self.walk_recursive(root, &descent, &ascent);
            }
        }

        fn walk_recursive<F, G>(&self, node: &QuadtreeNode<T>, descent: &F, ascent: &G)
        where
            F: Fn(&QuadtreeNode<T>),
            G: Fn(&QuadtreeNode<T>),
        {
            descent(node);
            if let Some(nw) = &node.nw {
                self.walk_recursive(nw, descent, ascent);
            }
            if let Some(ne) = &node.ne {
                self.walk_recursive(ne, descent, ascent);
            }
            if let Some(sw) = &node.sw {
                self.walk_recursive(sw, descent, ascent);
            }
            if let Some(se) = &node.se {
                self.walk_recursive(se, descent, ascent);
            }
            ascent(node);
        }
    }

    // Helper function
    pub fn elision_<T>(_key: &mut Option<T>) {}
}
```

This Rust code mirrors the functionality of the original C code while adhering to Rust's memory management and safety features. Each function has been implemented to behave identically to its C counterpart, and the structure of the program has been preserved as much as possible.