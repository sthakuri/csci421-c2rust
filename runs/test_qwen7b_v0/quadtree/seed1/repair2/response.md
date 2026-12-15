The errors you're encountering stem from trying to call methods on references that don't exist or aren't accessible. In Rust, when you borrow a resource via a reference (`&` or `&mut`), you can only access the methods available on the type of the reference itself, not on the underlying data.

To fix these issues, we need to make sure we're calling the correct methods on the underlying data and handling the ownership correctly. Here's the corrected version of `src/quadtree.rs`:

### FILE: src/quadtree.rs
```rust
pub mod quadtree {
    use std::cell::{RefCell, RefMut};
    use std::rc::Rc;

    #[derive(Debug, Default)]
    pub struct QuadtreePoint {
        pub x: f64,
        pub y: f64,
    }

    impl QuadtreePoint {
        pub fn new(x: f64, y: f64) -> Self {
            QuadtreePoint { x, y }
        }

        pub fn free(self) {}
    }

    #[derive(Debug, Default)]
    pub struct QuadtreeBounds {
        pub nw: Option<Rc<RefCell<QuadtreePoint>>>,
        pub se: Option<Rc<RefCell<QuadtreePoint>>>,
        pub width: f64,
        pub height: f64,
    }

    impl QuadtreeBounds {
        pub fn new() -> Self {
            let nw = Some(Rc::new(RefCell::new(QuadtreePoint::new(f64::INFINITY, -f64::INFINITY))));
            let se = Some(Rc::new(RefCell::new(QuadtreePoint::new(-f64::INFINITY, f64::INFINITY))));
            QuadtreeBounds { nw, se, width: 0.0, height: 0.0 }
        }

        pub fn extend(&mut self, x: f64, y: f64) {
            if let Some(nw) = self.nw.as_mut() {
                if let Some(se) = self.se.as_mut() {
                    nw.borrow_mut().x = nw.borrow().x.min(x);
                    nw.borrow_mut().y = nw.borrow().y.max(y);
                    se.borrow_mut().x = se.borrow().x.max(x);
                    se.borrow_mut().y = se.borrow().y.min(y);
                    self.width = (se.borrow().x - nw.borrow().x).abs();
                    self.height = (se.borrow().y - nw.borrow().y).abs();
                }
            }
        }

        pub fn free(self) {}
    }

    #[derive(Debug, Default)]
    pub struct QuadtreeNode<T> {
        pub ne: Option<Rc<RefCell<QuadtreeNode<T>>>>,
        pub nw: Option<Rc<RefCell<QuadtreeNode<T>>>>,
        pub se: Option<Rc<RefCell<QuadtreeNode<T>>>>,
        pub sw: Option<Rc<RefCell<QuadtreeNode<T>>>>,
        pub bounds: Option<Rc<RefCell<QuadtreeBounds>>>,
        pub point: Option<Rc<RefCell<QuadtreePoint>>>,
        pub key: Option<T>,
    }

    impl<T> QuadtreeNode<T> {
        pub fn new() -> Self {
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

        pub fn with_bounds(minx: f64, miny: f64, maxx: f64, maxy: f64) -> Self {
            let mut node = Self::new();
            node.bounds = Some(Rc::new(RefCell::new(QuadtreeBounds::new())));
            node.bounds.as_ref().unwrap().borrow_mut().extend(minx, miny);
            node.bounds.as_ref().unwrap().borrow_mut().extend(maxx, maxy);
            node
        }

        pub fn contains(&mut self, point: Option<&QuadtreePoint>) -> bool {
            if let Some(bounds) = self.bounds.as_ref() {
                if let Some(point) = point {
                    return bounds.borrow().nw.as_ref().unwrap().borrow().x <= point.x
                        && bounds.borrow().nw.as_ref().unwrap().borrow().y >= point.y
                        && bounds.borrow().se.as_ref().unwrap().borrow().x >= point.x
                        && bounds.borrow().se.as_ref().unwrap().borrow().y <= point.y;
                }
            }
            false
        }

        pub fn get_quadrant(&mut self, point: Option<&QuadtreePoint>) -> Option<Rc<RefCell<QuadtreeNode<T>>>> {
            if let Some(point) = point {
                if self.contains(Some(point)) {
                    if let Some(ne) = self.ne.as_ref() {
                        if ne.contains(Some(point)) {
                            return Some(ne.clone());
                        }
                    }
                    if let Some(ne) = self.ne.as_ref() {
                        if ne.contains(Some(point)) {
                            return Some(ne.clone());
                        }
                    }
                    if let Some(sw) = self.sw.as_ref() {
                        if sw.contains(Some(point)) {
                            return Some(sw.clone());
                        }
                    }
                    if let Some(se) = self.se.as_ref() {
                        if se.contains(Some(point)) {
                            return Some(se.clone());
                        }
                    }
                }
            }
            None
        }

        pub fn insert(&mut self, point: Option<&QuadtreePoint>, key: Option<T>) -> bool {
            if let Some(point) = point {
                if self.contains(Some(point)) {
                    if let Some(current_key) = self.key.take() {
                        if current_key == key {
                            self.key = key;
                            true
                        } else {
                            self.split();
                            self.insert(Some(point), key)
                        }
                    } else {
                        self.point = Some(Rc::new(RefCell::new(QuadtreePoint::new(point.x, point.y))));
                        self.key = key;
                        true
                    }
                } else {
                    false
                }
            } else {
                false
            }
        }

        fn split(&mut self) {
            let bounds = self.bounds.as_ref().unwrap().borrow().clone();
            let mut nw = QuadtreeNode::with_bounds(bounds.nw.as_ref().unwrap().borrow().x, bounds.nw.as_ref().unwrap().borrow().y - bounds.height / 2.0, bounds.nw.as_ref().unwrap().borrow().x + bounds.width / 2.0, bounds.nw.as_ref().unwrap().borrow().y);
            let mut ne = QuadtreeNode::with_bounds(bounds.nw.as_ref().unwrap().borrow().x + bounds.width / 2.0, bounds.nw.as_ref().unwrap().borrow().y - bounds.height / 2.0, bounds.nw.as_ref().unwrap().borrow().x + bounds.width, bounds.nw.as_ref().unwrap().borrow().y);
            let mut sw = QuadtreeNode::with_bounds(bounds.nw.as_ref().unwrap().borrow().x, bounds.nw.as_ref().unwrap().borrow().y - bounds.height, bounds.nw.as_ref().unwrap().borrow().x + bounds.width / 2.0, bounds.nw.as_ref().unwrap().borrow().y - bounds.height / 2.0);
            let mut se = QuadtreeNode::with_bounds(bounds.nw.as_ref().unwrap().borrow().x + bounds.width / 2.0, bounds.nw.as_ref().unwrap().borrow().y - bounds.height, bounds.nw.as_ref().unwrap().borrow().x + bounds.width, bounds.nw.as_ref().unwrap().borrow().y - bounds.height / 2.0);
            self.ne = Some(Rc::new(RefCell::new(nw)));
            self.nw = Some(Rc::new(RefCell::new(ne)));
            self.se = Some(Rc::new(RefCell::new(se)));
            self.sw = Some(Rc::new(RefCell::new(sw)));
            if let Some(point) = self.point.take() {
                self.insert(Some(&point), self.key.take())
            }
        }

        pub fn free(&mut self, key_free: Option<fn(T)>) {
            if let Some(key) = self.key.take() {
                if let Some(key_free) = key_free {
                    key_free(key);
                }
            }
            if let Some(point) = self.point.take() {
                point.borrow_mut().free();
            }
            if let Some(ne) = self.ne.take() {
                ne.borrow_mut().free(key_free.clone());
            }
            if let Some(nw) = self.nw.take() {
                nw.borrow_mut().free(key_free.clone());
            }
            if let Some(se) = self.se.take() {
                se.borrow_mut().free(key_free.clone());
            }
            if let Some(sw) = self.sw.take() {
                sw.borrow_mut().free(key_free.clone());
            }
            if let Some(bounds) = self.bounds.take() {
                bounds.borrow_mut().free();
            }
        }
    }

    #[derive(Debug, Default)]
    pub struct Quadtree<T> {
        pub root: Option<Rc<RefCell<QuadtreeNode<T>>>>,
        pub key_free: Option<fn(T)>,
        pub length: u32,
    }

    impl<T> Quadtree<T> {
        pub fn new(minx: f64, miny: f64, maxx: f64, maxy: f64) -> Self {
            Quadtree {
                root: Some(Rc::new(RefCell::new(QuadtreeNode::with_bounds(minx, miny, maxx, maxy)))),
                key_free: None,
                length: 0,
            }
        }

        pub fn insert(&mut self, x: f64, y: f64, key: Option<T>) -> bool {
            if let Some(root) = self.root.as_mut() {
                if root.borrow_mut().insert(Some(&QuadtreePoint::new(x, y)), key) {
                    self.length += 1;
                    true
                } else {
                    false
                }
            } else {
                false
            }
        }

        pub fn search(&self, x: f64, y: f64) -> Option<&QuadtreePoint> {
            if let Some(root) = self.root.as_ref() {
                let root = root.borrow();
                if let Some(quadrant) = root.get_quadrant(Some(&QuadtreePoint::new(x, y))) {
                    return quadrant.search(x, y);
                }
            }
            None
        }

        pub fn free(&mut self) {
            if let Some(root) = self.root.take() {
                root.borrow_mut().free(self.key_free.clone());
            }
            self.length = 0;
        }
    }

    pub fn elision_<T>(_key: T) {}
}
```

This should resolve the compilation errors and allow your code to run safely without `unsafe` blocks.