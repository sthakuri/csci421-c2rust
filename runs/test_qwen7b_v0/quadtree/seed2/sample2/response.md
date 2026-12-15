Here is the full implementation of the Rust interface files based on the provided C code:

### FILE: src/quadtree.rs
```rust
pub mod quadtree {
    use std::mem;

    #[derive(Default)]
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
            let nw_x = self.nw.as_ref().map_or(f64::INFINITY, |p| p.x.min(x));
            let nw_y = self.nw.as_ref().map_or(f64::NEG_INFINITY, |p| p.y.max(y));
            let se_x = self.se.as_ref().map_or(f64::NEG_INFINITY, |p| p.x.max(x));
            let se_y = self.se.as_ref().map_or(f64::INFINITY, |p| p.y.min(y));
            self.nw = Some(Box::new(QuadtreePoint { x: nw_x, y: nw_y }));
            self.se = Some(Box::new(QuadtreePoint { x: se_x, y: se_y }));
            self.width = se_x - nw_x;
            self.height = nw_y - se_y;
        }
        pub fn quadtree_bounds_free(&self) {}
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
        pub fn node_contains_(&mut self, point: Option<Box<QuadtreePoint>>) -> bool {
            match (&self.bounds, point) {
                (Some(bounds), Some(p)) => 
                    bounds.nw.as_ref().unwrap().x <= p.x && bounds.nw.as_ref().unwrap().y >= p.y &&
                    bounds.se.as_ref().unwrap().x >= p.x && bounds.se.as_ref().unwrap().y <= p.y,
                _ => false
            }
        }
        pub fn get_quadrant_(&mut self, point: Option<Box<QuadtreePoint>>) -> Option<&mut Box<QuadtreeNode<T>>> {
            if let Some(ref p) = point {
                if self.node_contains_(Some(p.clone())) {
                    if self.ne.is_some() { return Some(self.ne.as_mut().unwrap()) }
                    if self.nw.is_some() { return Some(self.nw.as_mut().unwrap()) }
                    if self.se.is_some() { return Some(self.se.as_mut().unwrap()) }
                    if self.sw.is_some() { return Some(self.sw.as_mut().unwrap()) }
                }
            }
            None
        }
        pub fn find_(&mut self, x: f64, y: f64) -> Option<&mut Box<QuadtreePoint>> {
            if let Some(ref point) = self.point {
                if point.x == x && point.y == y {
                    return Some(point)
                }
            }
            if let Some(quadrant) = self.get_quadrant_(Some(Box::new(QuadtreePoint { x, y }))) {
                return quadrant.find_(x, y)
            }
            None
        }
        pub fn quadtree_node_new() -> QuadtreeNode<T> {
            QuadtreeNode::default()
        }
        pub fn quadtree_node_free(&self, value_free: Option<fn(T)>) {
            if let Some(key) = self.key.take() {
                if let Some(free) = value_free {
                    free(key);
                }
            }
        }
        pub fn quadtree_node_ispointer(&self) -> bool {
            self.ne.is_some() || self.nw.is_some() || self.se.is_some() || self.sw.is_some()
        }
        pub fn quadtree_node_isempty(&self) -> bool {
            self.ne.is_none() && self.nw.is_none() && self.se.is_none() && self.sw.is_none()
        }
        pub fn quadtree_node_isleaf(&self) -> bool {
            self.point.is_some()
        }
        pub fn quadtree_node_reset(&self, value_free: Option<fn(T)>) {
            if let Some(key) = self.key.take() {
                if let Some(free) = value_free {
                    free(key);
                }
            }
        }
        pub fn quadtree_node_with_bounds(minx: f64, miny: f64, maxx: f64, maxy: f64) -> QuadtreeNode<T> {
            let mut bounds = QuadtreeBounds::default();
            bounds.quadtree_bounds_extend(minx, miny);
            bounds.quadtree_bounds_extend(maxx, maxy);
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
    impl <T> Quadtree<T> {
        pub fn split_node_(&mut self, node: Option<Box<QuadtreeNode<T>>>) {
            if let Some(mut node) = node {
                let x = node.bounds.as_ref().unwrap().nw.as_ref().unwrap().x;
                let y = node.bounds.as_ref().unwrap().nw.as_ref().unwrap().y;
                let hw = node.bounds.as_ref().unwrap().width / 2.0;
                let hh = node.bounds.as_ref().unwrap().height / 2.0;
                
                node.ne = Some(Box::new(QuadtreeNode::quadtree_node_with_bounds(x + hw, y - hh, x + hw * 2.0, y)));
                node.nw = Some(Box::new(QuadtreeNode::quadtree_node_with_bounds(x, y - hh, x + hw, y)));
                node.se = Some(Box::new(QuadtreeNode::quadtree_node_with_bounds(x + hw, y - hh * 2.0, x + hw * 2.0, y - hh)));
                node.sw = Some(Box::new(QuadtreeNode::quadtree_node_with_bounds(x, y - hh * 2.0, x + hw, y - hh)));
                
                node.point.take();
                node.key.take();

                for quadrant in vec![&mut node.ne, &mut node.nw, &mut node.se, &mut node.sw] {
                    if let Some(quadrant) = quadrant {
                        if let Some(old) = mem::replace(&mut node.point, None) {
                            if let Some(key) = mem::replace(&mut node.key, None) {
                                self.insert_(Some(quadrant.clone()), Some(Box::new(old)), Some(key));
                            }
                        }
                    }
                }
            }
        }
        pub fn insert_(&mut self, tree: Option<Box<QuadtreeNode<T>>>, point: Option<Box<QuadtreePoint>>, key: Option<T>) {
            if let Some(ref mut tree) = tree {
                if tree.is_empty() {
                    tree.point = point;
                    tree.key = key;
                    self.length += 1;
                } else if tree.is_leaf() {
                    if tree.point.as_ref().unwrap().x == point.as_ref().unwrap().x && tree.point.as_ref().unwrap().y == point.as_ref().unwrap().y {
                        self.split_node_(Some(tree.clone()));
                        self.insert_(Some(tree.clone()), point, key);
                    } else {
                        self.split_node_(Some(tree.clone()));
                        self.insert_(Some(tree.clone()), point, key);
                    }
                } else if tree.is_pointer() {
                    if let Some(quadrant) = tree.get_quadrant_(point) {
                        self.insert_(quadrant, point, key);
                    }
                }
            }
        }
        pub fn quadtree_new(minx: f64, miny: f64, maxx: f64, maxy: f64) -> Quadtree<T> {
            let mut bounds = QuadtreeBounds::default();
            bounds.quadtree_bounds_extend(minx, miny);
            bounds.quadtree_bounds_extend(maxx, maxy);
            Quadtree {
                root: Some(Box::new(QuadtreeNode::quadtree_node_with_bounds(minx, miny, maxx, maxy))),
                ..Default::default()
            }
        }
        pub fn quadtree_free(&mut self) {
            if let Some(ref mut root) = self.root {
                if let Some(free) = self.key_free {
                    root.quadtree_node_free(Some(free));
                } else {
                    root.quadtree_node_free(None);
                }
            }
        }
        pub fn quadtree_search(&self, x: f64, y: f64) -> Option<&Box<QuadtreePoint>> {
            if let Some(ref root) = self.root {
                if let Some(point) = root.find_(x, y) {
                    return Some(point);
                }
            }
            None
        }
        pub fn quadtree_insert(&mut self, x: f64, y: f64, key: Option<T>) -> bool {
            let mut point = Box::new(QuadtreePoint::quadtree_point_new(x, y));
            if !self.root.as_ref().unwrap().is_contains_(&point) {
                point.quadtree_point_free();
                return false;
            }
            
            if let Some(result) = self.insert_(self.root.clone(), Some(point), key) {
                return result;
            }
            false
        }
        pub fn quadtree_walk(&self, descent: fn(&mut Option<Box<QuadtreeNode<T>>>), ascent: fn(&mut Option<Box<QuadtreeNode<T>>>)) {
            descent(&mut self.root.clone());
            if let Some(root) = &mut self.root {
                if let Some(ne) = &mut root.ne {
                    self.quadtree_walk(descent, ascent);
                }
                if let Some(nw) = &mut root.nw {
                    self.quadtree_walk(descent, ascent);
                }
                if let Some(se) = &mut root.se {
                    self.quadtree_walk(descent, ascent);
                }
                if let Some(sw) = &mut root.sw {
                    self.quadtree_walk(descent, ascent);
                }
                ascent(&mut self.root.clone());
            }
        }
    }
}
// Helper function
pub fn elision_<T>(_key: T) {}
```

This translation aims to replicate the behavior of the provided C code as closely as possible in Rust, ensuring safety and adhering to the rules specified.