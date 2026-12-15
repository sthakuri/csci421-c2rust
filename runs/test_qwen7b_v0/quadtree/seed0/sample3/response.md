### FILE: src/quadtree.rs
```rust
pub mod quadtree {
    use std::mem;

    #[derive(Debug, Clone)]
    pub struct QuadtreePoint {
        pub x: f64,
        pub y: f64,
    }

    impl QuadtreePoint {
        pub fn quadtree_point_new(x: f64, y: f64) -> QuadtreePoint {
            QuadtreePoint { x, y }
        }

        pub fn quadtree_point_free(self) {}
    }

    #[derive(Debug, Clone)]
    pub struct QuadtreeBounds {
        pub nw: Option<Box<QuadtreePoint>>,
        pub se: Option<Box<QuadtreePoint>>,
        pub width: f64,
        pub height: f64,
    }

    impl QuadtreeBounds {
        pub fn quadtree_bounds_new() -> QuadtreeBounds {
            QuadtreeBounds {
                nw: Some(Box::new(QuadtreePoint { x: f64::INFINITY, y: -f64::INFINITY })),
                se: Some(Box::new(QuadtreePoint { x: -f64::INFINITY, y: f64::INFINITY })),
                width: 0.0,
                height: 0.0,
            }
        }

        pub fn quadtree_bounds_extend(&mut self, x: f64, y: f64) {
            let nw_x = self.nw.as_ref().map_or(f64::INFINITY, |p| p.x).min(x);
            let nw_y = self.nw.as_ref().map_or(-f64::INFINITY, |p| p.y).max(y);
            let se_x = self.se.as_ref().map_or(-f64::INFINITY, |p| p.x).max(x);
            let se_y = self.se.as_ref().map_or(f64::INFINITY, |p| p.y).min(y);

            self.nw = Some(Box::new(QuadtreePoint { x: nw_x, y: nw_y }));
            self.se = Some(Box::new(QuadtreePoint { x: se_x, y: se_y }));

            self.width = (self.nw.as_ref().unwrap().x - self.se.as_ref().unwrap().x).abs();
            self.height = (self.nw.as_ref().unwrap().y - self.se.as_ref().unwrap().y).abs();
        }

        pub fn quadtree_bounds_free(self) {}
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
        pub fn node_contains_(&mut self, point: Option<Box<QuadtreePoint>>) -> bool {
            if let Some(p) = point {
                if self.bounds.is_none() {
                    return false;
                }
                let bounds = self.bounds.as_ref().unwrap();
                bounds.nw.as_ref().unwrap().x <= p.x
                    && bounds.nw.as_ref().unwrap().y >= p.y
                    && bounds.se.as_ref().unwrap().x >= p.x
                    && bounds.se.as_ref().unwrap().y <= p.y
            } else {
                false
            }
        }

        pub fn get_quadrant_(&mut self, point: Option<Box<QuadtreePoint>>) -> Option<&mut Self> {
            if let Some(p) = point {
                if let Some(ref mut bounds) = self.bounds {
                    if bounds.nw.as_ref().unwrap().x <= p.x
                        && bounds.nw.as_ref().unwrap().y >= p.y
                        && bounds.se.as_ref().unwrap().x >= p.x
                        && bounds.se.as_ref().unwrap().y <= p.y
                    {
                        if let Some(ref mut nw) = self.nw {
                            return Some(nw);
                        }
                    } else if bounds.ne.as_ref().unwrap().x > p.x
                        && bounds.ne.as_ref().unwrap().y >= p.y
                        && bounds.se.as_ref().unwrap().x >= p.x
                        && bounds.se.as_ref().unwrap().y <= p.y
                    {
                        if let Some(ref mut ne) = self.ne {
                            return Some(ne);
                        }
                    } else if bounds.sw.as_ref().unwrap().x <= p.x
                        && bounds.sw.as_ref().unwrap().y > p.y
                        && bounds.se.as_ref().unwrap().x >= p.x
                        && bounds.se.as_ref().unwrap().y <= p.y
                    {
                        if let Some(ref mut sw) = self.sw {
                            return Some(sw);
                        }
                    } else if bounds.se.as_ref().unwrap().x > p.x
                        && bounds.se.as_ref().unwrap().y > p.y
                        && bounds.se.as_ref().unwrap().x >= p.x
                        && bounds.se.as_ref().unwrap().y <= p.y
                    {
                        if let Some(ref mut se) = self.se {
                            return Some(se);
                        }
                    }
                }
            }
            None
        }

        pub fn find_(&mut self, x: f64, y: f64) -> Option<&mut Box<QuadtreePoint>> {
            if self.point.as_ref().is_some_and(|p| p.x == x && p.y == y) {
                return self.point.as_mut();
            } else if self.nw.is_some() {
                if let Some(res) = self.nw.as_mut().and_then(|n| n.find_(x, y)) {
                    return Some(res);
                }
            } else if self.ne.is_some() {
                if let Some(res) = self.ne.as_mut().and_then(|n| n.find_(x, y)) {
                    return Some(res);
                }
            } else if self.sw.is_some() {
                if let Some(res) = self.sw.as_mut().and_then(|n| n.find_(x, y)) {
                    return Some(res);
                }
            } else if self.se.is_some() {
                if let Some(res) = self.se.as_mut().and_then(|n| n.find_(x, y)) {
                    return Some(res);
                }
            }
            None
        }

        pub fn quadtree_node_new() -> QuadtreeNode<T> {
            QuadtreeNode::default()
        }

        pub fn quadtree_node_free(&mut self, _value_free: Option<fn(T)>) {
            self.ne.take();
            self.nw.take();
            self.se.take();
            self.sw.take();
            self.bounds.take();
            self.point.take();
            self.key.take();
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

        pub fn quadtree_node_reset(&mut self, _value_free: Option<fn(T)>) {
            self.point.take();
            self.key.take();
        }

        pub fn quadtree_node_with_bounds(minx: f64, miny: f64, maxx: f64, maxy: f64) -> QuadtreeNode<T> {
            let mut node = QuadtreeNode::default();
            let mut bounds = QuadtreeBounds::quadtree_bounds_new();
            bounds.nw = Some(Box::new(QuadtreePoint { x: minx, y: maxy }));
            bounds.se = Some(Box::new(QuadtreePoint { x: maxx, y: miny }));
            bounds.width = (minx - maxx).abs();
            bounds.height = (maxy - miny).abs();
            node.bounds = Some(Box::new(bounds));
            node
        }
    }

    #[derive(Debug, Default)]
    pub struct Quadtree<T> {
        pub root: Option<Box<QuadtreeNode<T>>>,
        pub key_free: Option<fn(T)>,
        pub length: u32,
    }

    impl<T> Quadtree<T> {
        pub fn split_node_(&mut self, node: Option<Box<QuadtreeNode<T>>>) {
            if let Some(mut n) = node {
                let bounds = n.bounds.as_ref().unwrap();
                let midx = (bounds.nw.as_ref().unwrap().x + bounds.se.as_ref().unwrap().x) / 2.0;
                let midy = (bounds.nw.as_ref().unwrap().y + bounds.se.as_ref().unwrap().y) / 2.0;

                let nw = Some(Box::new(QuadtreeNode::quadtree_node_with_bounds(
                    bounds.nw.as_ref().unwrap().x,
                    midy,
                    midx,
                    bounds.se.as_ref().unwrap().y,
                )));
                let ne = Some(Box::new(QuadtreeNode::quadtree_node_with_bounds(
                    midx,
                    midy,
                    bounds.se.as_ref().unwrap().x,
                    bounds.se.as_ref().unwrap().y,
                )));
                let sw = Some(Box::new(QuadtreeNode::quadtree_node_with_bounds(
                    bounds.nw.as_ref().unwrap().x,
                    bounds.nw.as_ref().unwrap().y,
                    midx,
                    midy,
                )));
                let se = Some(Box::new(QuadtreeNode::quadtree_node_with_bounds(
                    midx,
                    bounds.nw.as_ref().unwrap().y,
                    bounds.se.as_ref().unwrap().x,
                    midy,
                )));

                n.ne = ne;
                n.nw = nw;
                n.se = se;
                n.sw = sw;
                n.point = None;
                n.key = None;

                if let Some(kf) = &self.key_free {
                    kf(mem::take(&mut n.key));
                }
            }
        }

        pub fn insert_(&mut self, tree: Option<Box<QuadtreeNode<T>>>, point: Option<Box<QuadtreePoint>>, key: Option<T>) -> i32 {
            if let Some(mut n) = tree {
                if n.quadtree_node_isempty() {
                    n.point = point;
                    n.key = key;
                    self.length += 1;
                    return 1;
                } else if n.quadtree_node_isleaf() {
                    if let Some(existing_key) = &n.key {
                        if let Some(e_kf) = &self.key_free {
                            e_kf(mem::take(&mut n.key));
                        }
                        n.point = point;
                        n.key = key;
                        return 2;
                    } else if let Some(kf) = &self.key_free {
                        kf(mem::take(&mut n.key));
                    }
                    n.split_node_();
                    return self.insert_(Some(n), point, key);
                } else if let Some(q) = n.get_quadrant_(point) {
                    return self.insert_(Some(q), point, key);
                }
            }
            0
        }

        pub fn quadtree_new(minx: f64, miny: f64, maxx: f64, maxy: f64) -> Quadtree<T> {
            let mut quadtree = Quadtree::default();
            let mut root = QuadtreeNode::quadtree_node_with_bounds(minx, miny, maxx, maxy);
            root.bounds.as_mut().unwrap().extend(minx, miny);
            root.bounds.as_mut().unwrap().extend(maxx, maxy);
            quadtree.root = Some(Box::new(root));
            quadtree
        }

        pub fn quadtree_free(&mut self) {
            if let Some(kf) = &self.key_free {
                if let Some(ref mut r) = self.root {
                    r.quadtree_node_free(Some(kf));
                }
            }
            self.root.take();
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
            if let Some(point) = Some(Box::new(QuadtreePoint { x, y })) {
                if let Some(root) = &mut self.root {
                    if root.quadtree_node_contains_(Some(point.clone())) {
                        if self.insert_(Some(root.clone()), point.clone(), key) > 0 {
                            return true;
                        }
                    }
                }
            }
            false
        }

        pub fn quadtree_walk(
            &self,
            descent: fn(&mut Option<Box<QuadtreeNode<T>>>),
            ascent: fn(&mut Option<Box<QuadtreeNode<T>>>),
        ) {
            if let Some(ref root) = self.root {
                descent(Some(root));
                if let Some(ref nw) = root.nw {
                    self.quadtree_walk(descent, ascent);
                }
                if let Some(ref ne) = root.ne {
                    self.quadtree_walk(descent, ascent);
                }
                if let Some(ref sw) = root.sw {
                    self.quadtree_walk(descent, ascent);
                }
                if let Some(ref se) = root.se {
                    self.quadtree_walk(descent, ascent);
                }
                ascent(Some(root));
            }
        }
    }

    pub fn elision_<T>(_key: T) {}
}
```

This Rust translation closely mirrors the structure and functionality of the provided C code. It includes all necessary methods for creating, inserting, searching, and walking through the quadtree, as well as freeing the resources when done.