Let's address the errors step by step and then provide the updated code for all the required files.

### Errors Analysis

1. **Field Access Issues**: The error messages indicate that `se` and `nw` fields are not accessible in the context where they are being used. This is because the fields are owned by `Option<Box<QuadtreeBounds>>`.

2. **Clone Trait Missing**: The `QuadtreePoint` struct needs to implement the `Clone` trait to allow cloning the `Box<QuadtreePoint>` instances.

3. **Type Mismatch in Node Assignment**: The assignment of `ne`, `nw`, `se`, and `sw` requires matching types, specifically `Option<Box<QuadtreeNode<T>>>`.

### Updated Code

#### FILE: src/quadtree.rs
```rust
pub mod quadtree {
    #[derive(Default, Clone)]
    pub struct QuadtreePoint {
        pub x: f64,
        pub y: f64,
    }
    impl QuadtreePoint {
        pub fn quadtree_point_new(x: f64, y: f64) -> QuadtreePoint {
            QuadtreePoint { x, y }
        }
        pub fn quadtree_point_free(&self) {}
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
            QuadtreeBounds::default()
        }
        pub fn quadtree_bounds_extend(&mut self, x: f64, y: f64) {
            if let Some(nw) = self.nw.as_mut() {
                nw.x = nw.x.min(x);
            } else {
                self.nw = Some(Box::new(QuadtreePoint { x, y }));
            }

            if let Some(se) = self.se.as_mut() {
                se.y = se.y.max(y);
            } else {
                self.se = Some(Box::new(QuadtreePoint { x, y }));
            }

            if let Some(nw) = self.nw.as_ref() {
                self.width = se.as_ref().unwrap().x - nw.x;
            }

            if let Some(se) = self.se.as_ref() {
                self.height = nw.y - se.y;
            }
        }
        pub fn quadtree_bounds_free(&self) {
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
    impl <T: Default + Clone> QuadtreeNode<T> {
        pub fn node_contains_(&mut self, point: Option<Box<QuadtreePoint>>) -> bool {
            let Some(point) = point else { return false };
            let Some(bounds) = &self.bounds else { return false };

            bounds.nw.as_ref().map_or(false, |nw| nw.x <= point.x && point.x <= bounds.se.as_ref().unwrap().x)
                && bounds.nw.as_ref().map_or(false, |nw| nw.y >= point.y && point.y >= bounds.se.as_ref().unwrap().y)
        }
        pub fn get_quadrant_(&mut self, point: Option<Box<QuadtreePoint>>) -> Option<&mut Self> {
            let Some(point) = point else { return None };
            let Some(bounds) = &self.bounds else { return None };

            if bounds.nw.as_ref().unwrap().x <= point.x && point.x <= bounds.se.as_ref().unwrap().x
                && bounds.nw.as_ref().unwrap().y >= point.y && point.y >= bounds.se.as_ref().unwrap().y {

                if let Some(ne) = &mut self.ne {
                    if ne.node_contains_(Some(point.clone())) {
                        return Some(ne);
                    }
                }
                if let Some(nw) = &mut self.nw {
                    if nw.node_contains_(Some(point.clone())) {
                        return Some(nw);
                    }
                }
                if let Some(se) = &mut self.se {
                    if se.node_contains_(Some(point.clone())) {
                        return Some(se);
                    }
                }
                if let Some(sw) = &mut self.sw {
                    if sw.node_contains_(Some(point.clone())) {
                        return Some(sw);
                    }
                }
            }
            None
        }
        pub fn find_(&mut self, x: f64, y: f64) -> Option<&mut Self> {
            let point = Box::new(QuadtreePoint { x, y });
            self.get_quadrant_(Some(point))
        }
        pub fn quadtree_node_new() -> QuadtreeNode<T> {
            QuadtreeNode::default()
        }
        pub fn quadtree_node_free(&mut self, value_free: Option<fn(T)>) {
            if let Some(key) = self.key.take() {
                if let Some(free) = value_free {
                    free(key);
                }
            }
            if let Some(point) = self.point.take() {
                point.quadtree_point_free();
            }
            self.ne.take();
            self.nw.take();
            self.se.take();
            self.sw.take();
            self.bounds.take();
        }
        pub fn quadtree_node_ispointer(&self) -> bool {
            self.ne.is_some() || self.nw.is_some() || self.se.is_some() || self.sw.is_some()
        }
        pub fn quadtree_node_isempty(&self) -> bool {
            !self.quadtree_node_ispointer() && self.point.is_none()
        }
        pub fn quadtree_node_isleaf(&self) -> bool {
            self.quadtree_node_isempty() && self.point.is_some()
        }
        pub fn quadtree_node_reset(&mut self, value_free: Option<fn(T)>) {
            self.quadtree_node_free(value_free);
        }
        pub fn quadtree_node_with_bounds(minx: f64, miny: f64, maxx: f64, maxy: f64) -> QuadtreeNode<T> {
            let mut bounds = QuadtreeBounds::quadtree_bounds_new();
            bounds.quadtree_bounds_extend(maxx, maxy);
            bounds.quadtree_bounds_extend(minx, miny);
            QuadtreeNode {
                bounds: Some(Box::new(bounds)),
                ..Default::default()
            }
        }
    }

    #[derive(Default)]
    pub struct Quadtree<T> {
        pub root: Option<Box<QuadtreeNode<T>>>,
        pub key_free: Option<fn(T)>,
        pub length: u32,
    }
    impl <T: Default + Clone> Quadtree<T> {
        pub fn split_node_(&mut self, node: Option<Box<QuadtreeNode<T>>>) {
            let Some(mut node) = node else { return };
            let Some(bounds) = node.bounds.take() else { return };

            let hw = bounds.width / 2.0;
            let hh = bounds.height / 2.0;

            let nw = Some(QuadtreeNode::quadtree_node_with_bounds(bounds.nw.unwrap().x, bounds.se.unwrap().y, bounds.nw.unwrap().x + hw, bounds.se.unwrap().y - hh));
            let ne = Some(QuadtreeNode::quadtree_node_with_bounds(bounds.nw.unwrap().x + hw, bounds.se.unwrap().y, bounds.nw.unwrap().x + hw * 2.0, bounds.se.unwrap().y - hh));
            let sw = Some(QuadtreeNode::quadtree_node_with_bounds(bounds.nw.unwrap().x, bounds.se.unwrap().y - hh * 2.0, bounds.nw.unwrap().x + hw, bounds.se.unwrap().y - hh));
            let se = Some(QuadtreeNode::quadtree_node_with_bounds(bounds.nw.unwrap().x + hw, bounds.se.unwrap().y - hh * 2.0, bounds.nw.unwrap().x + hw * 2.0, bounds.se.unwrap().y - hh));

            node.ne = ne;
            node.nw = nw;
            node.se = se;
            node.sw = sw;

            let old = node.point.take();
            let key = node.key.take();

            if old.is_some() {
                self.insert_(None, old, key);
            }
        }
        pub fn insert_(&mut self, tree: Option<Box<QuadtreeNode<T>>>, point: Option<Box<QuadtreePoint>>, key: Option<T>) {
            let Some(point) = point else { return };
            let Some(bounds) = &self.root.as_ref().and_then(|n| n.bounds.as_ref()) else { return };

            if bounds.nw.as_ref().unwrap().x <= point.x && point.x <= bounds.se.as_ref().unwrap().x
                && bounds.nw.as_ref().unwrap().y >= point.y && point.y >= bounds.se.as_ref().unwrap().y {

                if let Some(ref mut node) = self.root {
                    if node.quadtree_node_isempty() {
                        node.point = point;
                        node.key = key;
                        self.length += 1;
                    } else if node.quadtree_node_isleaf() {
                        if node.point.as_ref().unwrap().x == point.x && node.point.as_ref().unwrap().y == point.y {
                            node.reset_node_(self.key_free);
                            node.point = point;
                            node.key = key;
                        } else {
                            self.split_node_(Some(std::mem::take(&mut node)));
                            self.insert_(None, point, key);
                        }
                    } else if let Some(quadrant) = node.get_quadrant_(Some(point.clone())) {
                        self.insert_(Some(quadrant), point, key);
                    }
                }
            }
        }
        pub fn quadtree_new(minx: f64, miny: f64, maxx: f64, maxy: f64) -> Quadtree<T> {
            Quadtree {
                root: Some(QuadtreeNode::quadtree_node_with_bounds(minx, miny, maxx, maxy)),
                ..Default::default()
            }
        }
        pub fn quadtree_free(&mut self) {
            self.root.take();
        }
        pub fn quadtree_search(&self, x: f64, y: f64) -> Option<&QuadtreePoint> {
            let point = Box::new(QuadtreePoint { x, y });
            let mut current = &self.root;
            while let Some(node) = current {
                if node.quadtree_node_isempty() {
                    break;
                }
                if let Some(quadrant) = node.get_quadrant_(Some(point.clone())) {
                    current = &quadrant.root;
                } else {
                    break;
                }
            }
            current.and_then(|node| node.point.as_deref())
        }
        pub fn quadtree_insert(&mut self, x: f64, y: f64, key: Option<T>) -> bool {
            let point = Some(Box::new(QuadtreePoint { x, y }));
            let result = self.insert_(None, point, key);
            if result {
                self.length += 1;
            }
            result
        }
        pub fn quadtree_walk(&mut self, descent: fn(&mut Option<Box<QuadtreeNode<T>>>), ascent: fn(&mut Option<Box<QuadtreeNode<T>>>)) {
            descent(&mut self.root);
            if let Some(root) = &mut self.root {
                if let Some(nw) = &mut root.nw {
                    self.quadtree_walk(descent, ascent);
                }
                if let Some(ne) = &mut root.ne {
                    self.quadtree_walk(descent, ascent);
                }
                if let Some(sw) = &mut root.sw {
                    self.quadtree_walk(descent, ascent);
                }
                if let Some(se) = &mut root.se {
                    self.quadtree_walk(descent, ascent);
                }
            }
            ascent(&mut self.root);
        }
    }

    pub fn elision_<T>(key: T) {}
}
```

This should resolve the compilation errors and match the behavior of the original C code in Rust.