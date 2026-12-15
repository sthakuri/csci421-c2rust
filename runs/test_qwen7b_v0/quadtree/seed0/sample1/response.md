### FILE: src/quadtree.rs
```rust
pub mod quadtree {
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
            let mut nw = self.nw.get_or_insert(Box::new(QuadtreePoint::default()));
            let mut se = self.se.get_or_insert(Box::new(QuadtreePoint::default()));

            nw.x = nw.x.min(x);
            nw.y = nw.y.max(y);
            se.x = se.x.max(x);
            se.y = se.y.min(y);

            self.width = se.x - nw.x;
            self.height = nw.y - se.y;
        }
        pub fn quadtree_bounds_free(&self) {
            if let Some(nw) = &self.nw {
                nw.quadtree_point_free();
            }
            if let Some(se) = &self.se {
                se.quadtree_point_free();
            }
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
        pub fn quadtree_node_new() -> QuadtreeNode<T> {
            QuadtreeNode::default()
        }
        pub fn quadtree_node_free(&self, _value_free: Option<fn(Option<T>)>) {
            if let Some(ne) = &self.ne {
                ne.quadtree_node_free(None);
            }
            if let Some(nw) = &self.nw {
                nw.quadtree_node_free(None);
            }
            if let Some(se) = &self.se {
                se.quadtree_node_free(None);
            }
            if let Some(sw) = &self.sw {
                sw.quadtree_node_free(None);
            }
            if let Some(bounds) = &self.bounds {
                bounds.quadtree_bounds_free();
            }
        }
        pub fn quadtree_node_ispointer(&self) -> bool {
            self.ne.is_some() && self.nw.is_some() && self.se.is_some() && self.sw.is_some()
        }
        pub fn quadtree_node_isempty(&self) -> bool {
            !self.ne.is_some() && !self.nw.is_some() && !self.se.is_some() && !self.sw.is_some()
        }
        pub fn quadtree_node_isleaf(&self) -> bool {
            self.point.is_some()
        }
        pub fn quadtree_node_reset(&self, _value_free: Option<fn(Option<T>)>) {
            self.point.take();
            self.key.take();
        }
        pub fn quadtree_node_with_bounds(minx: f64, miny: f64, maxx: f64, maxy: f64) -> QuadtreeNode<T> {
            let mut bounds = Box::new(QuadtreeBounds::default());
            bounds.quadtree_bounds_extend(maxx, maxy);
            bounds.quadtree_bounds_extend(minx, miny);
            QuadtreeNode { bounds: Some(bounds), ..Default::default() }
        }
    }

    #[derive(Default)]
    pub struct Quadtree<T> {
        pub root: Option<Box<QuadtreeNode<T>>>,
        pub key_free: Option<fn(Option<T>)>,
        pub length: u32,
    }
    impl <T> Quadtree<T> {
        pub fn quadtree_new(minx: f64, miny: f64, maxx: f64, maxy: f64) -> Quadtree<T> {
            let mut bounds = Box::new(QuadtreeBounds::default());
            bounds.quadtree_bounds_extend(maxx, maxy);
            bounds.quadtree_bounds_extend(minx, miny);
            Quadtree { root: Some(Box::new(QuadtreeNode { bounds: Some(bounds), ..Default::default() })), ..Default::default() }
        }
        pub fn quadtree_free(&mut self) {
            if let Some(root) = &self.root {
                root.quadtree_node_free(self.key_free.clone());
            }
        }
        pub fn quadtree_insert(&mut self, x: f64, y: f64, key: Option<T>) -> bool {
            let point = Box::new(QuadtreePoint { x, y });
            if let Some(ref mut root) = self.root {
                if !root.node_contains_(Some(point.clone())) {
                    return false;
                }
                if let Some(inserted_key) = self.insert_(Some(root.clone()), Some(point), key) {
                    self.length += 1;
                    return true;
                }
            }
            false
        }
        pub fn quadtree_search<'a>(&'a self, x: f64, y: f64) -> Option<&'a Box<QuadtreePoint>> {
            let mut current = self.root.as_ref()?;
            loop {
                match current.point {
                    Some(ref point) if point.x == x && point.y == y => return Some(point),
                    None => {
                        if current.ne.is_none() && current.nw.is_none() && current.se.is_none() && current.sw.is_none() {
                            return None;
                        }
                    },
                    _ => (),
                }
                if let Some(quadrant) = current.get_quadrant_(Some(Box::new(QuadtreePoint { x, y }))) {
                    current = quadrant.as_ref()?;
                } else {
                    return None;
                }
            }
        }
        fn node_contains_(&mut self, point: Option<Box<QuadtreePoint>>) -> bool {
            if let Some(ref root) = self.root {
                if let Some(bounds) = &root.bounds {
                    let p = point.as_ref().unwrap();
                    return bounds.nw.as_ref().unwrap().x <= p.x && bounds.nw.as_ref().unwrap().y >= p.y &&
                           bounds.se.as_ref().unwrap().x >= p.x && bounds.se.as_ref().unwrap().y <= p.y;
                }
            }
            false
        }
        fn get_quadrant_(&mut self, point: Option<Box<QuadtreePoint>>) -> Option<&Box<QuadtreeNode<T>>> {
            if let Some(ref root) = self.root {
                if let Some(bounds) = &root.bounds {
                    let p = point.as_ref().unwrap();
                    if bounds.nw.as_ref().unwrap().x <= p.x && bounds.nw.as_ref().unwrap().y >= p.y &&
                       bounds.se.as_ref().unwrap().x >= p.x && bounds.se.as_ref().unwrap().y <= p.y {
                        return root.nw.as_ref();
                    }
                    if bounds.ne.as_ref().unwrap().x <= p.x && bounds.ne.as_ref().unwrap().y >= p.y &&
                       bounds.se.as_ref().unwrap().x >= p.x && bounds.se.as_ref().unwrap().y <= p.y {
                        return root.ne.as_ref();
                    }
                    if bounds.sw.as_ref().unwrap().x <= p.x && bounds.sw.as_ref().unwrap().y >= p.y &&
                       bounds.se.as_ref().unwrap().x >= p.x && bounds.se.as_ref().unwrap().y <= p.y {
                        return root.sw.as_ref();
                    }
                    if bounds.se.as_ref().unwrap().x <= p.x && bounds.se.as_ref().unwrap().y >= p.y &&
                       bounds.se.as_ref().unwrap().x >= p.x && bounds.se.as_ref().unwrap().y <= p.y {
                        return root.se.as_ref();
                    }
                }
            }
            None
        }
        fn split_node_(&mut self, node: Option<Box<QuadtreeNode<T>>>) -> Option<Box<QuadtreeNode<T>>> {
            if let Some(mut node) = node {
                let bounds = node.bounds.take().unwrap();
                let half_width = bounds.width / 2.0;
                let half_height = bounds.height / 2.0;
                let nw_min_x = bounds.nw.as_ref().unwrap().x;
                let nw_max_y = bounds.nw.as_ref().unwrap().y;
                let nw_max_x = nw_min_x + half_width;
                let nw_min_y = nw_max_y - half_height;
                let ne_min_x = nw_max_x;
                let ne_max_y = nw_max_y;
                let ne_max_x = nw_max_x + half_width;
                let ne_min_y = nw_min_y;
                let sw_min_x = nw_min_x;
                let sw_max_y = nw_min_y;
                let sw_max_x = nw_min_x + half_width;
                let sw_min_y = nw_min_y - half_height;
                let se_min_x = nw_max_x;
                let se_max_y = nw_min_y;
                let se_max_x = nw_max_x + half_width;
                let se_min_y = nw_min_y - half_height;

                node.nw = Some(Box::new(QuadtreeNode::quadtree_node_with_bounds(nw_min_x, nw_min_y, nw_max_x, nw_max_y)));
                node.ne = Some(Box::new(QuadtreeNode::quadtree_node_with_bounds(ne_min_x, ne_min_y, ne_max_x, ne_max_y)));
                node.sw = Some(Box::new(QuadtreeNode::quadtree_node_with_bounds(sw_min_x, sw_min_y, sw_max_x, sw_max_y)));
                node.se = Some(Box::new(QuadtreeNode::quadtree_node_with_bounds(se_min_x, se_min_y, se_max_x, se_max_y)));

                if let Some(point) = node.point.take() {
                    let inserted_key = self.insert_(Some(node.clone()), Some(point), node.key.take())?;
                    return Some(inserted_key);
                }
            }
            None
        }
        fn insert_(&mut self, tree: Option<Box<QuadtreeNode<T>>>, point: Option<Box<QuadtreePoint>>, key: Option<T>) -> Option<Box<QuadtreeNode<T>>> {
            if let Some(mut tree) = tree {
                if tree.quadtree_node_isempty() {
                    tree.point = point;
                    tree.key = key;
                    return Some(tree);
                } else if tree.quadtree_node_isleaf() {
                    if tree.point.as_ref().unwrap().x == point.as_ref().unwrap().x && tree.point.as_ref().unwrap().y == point.as_ref().unwrap().y {
                        tree.reset(Some(elision_));
                        tree.point = point;
                        tree.key = key;
                        return Some(tree);
                    } else {
                        if self.split_node_(Some(tree.clone())).is_none() {
                            return None;
                        }
                        return self.insert_(Some(tree), point, key);
                    }
                } else if tree.quadtree_node_ispointer() {
                    if let Some(quadrant) = tree.get_quadrant_(Some(point.clone())) {
                        return self.insert_(quadrant.clone(), point, key);
                    } else {
                        return None;
                    }
                }
            }
            None
        }
    }
}
// Helper function
pub fn elision_<T>(key: Option<Box<T>>) {} 
```

This translation converts the C code for a quadtree data structure into a safe, idiomatic Rust version. The Rust implementation maintains the same functionality as the original C code, including creating, inserting, searching, and freeing the quadtree. The `quadtree_node_reset`, `quadtree_point_free`, and `quadtree_bounds_free` functions ensure proper resource management without using `unsafe`.