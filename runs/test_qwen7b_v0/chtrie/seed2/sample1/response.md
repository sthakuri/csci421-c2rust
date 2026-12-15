### FILE: src/chtrie.rs
```rust
use std::collections::{HashMap, VecDeque};
use std::iter;

pub const SZ_MAX: usize = usize::MAX;
pub const INT_MAX: i32 = i32::MAX;

// Struct Definitions
#[derive(Debug)]
pub struct ChtrieEdge {
    pub next: Option<Box<ChtrieEdge>>,
    pub from: i32,
    pub sym: i32,
    pub to: i32,
}

#[derive(Debug)]
pub struct Chtrie {
    pub etab: HashMap<usize, Box<ChtrieEdge>>,
    pub idxpool: VecDeque<i32>,
    pub idxptr: i32,
    pub idxmax: i32,
    pub maxn: i32,
    pub alphsz: i32,
    pub ecap: usize,
}

impl Chtrie {
    pub fn new(n: usize, m: usize) -> Option<Self> {
        if n < 1 {
            n = 1;
        }
        if m < 1 {
            m = 1;
        }
        if n > INT_MAX as usize || m > INT_MAX as usize {
            return None;
        }

        let ecap = n + n / 3;
        if ecap > SZ_MAX {
            return None;
        }

        Some(Chtrie {
            etab: HashMap::with_capacity(ecap),
            idxpool: iter::once(0).chain((1..n as i32)).collect(),
            idxptr: 1,
            idxmax: n as i32,
            maxn: n as i32,
            alphsz: m as i32,
            ecap,
        })
    }

    pub fn walk(&mut self, from: i32, sym: i32, creat: i32) -> i32 {
        let h = ((from as usize * self.alphsz as usize) + sym as usize) % self.ecap;
        if let Some(edge) = self.etab.get_mut(&h) {
            if edge.from == from && edge.sym == sym {
                return edge.to;
            }
        }

        if creat != 0 {
            if self.idxptr == self.idxpool.len() as i32 && self.idxmax >= self.maxn {
                return -1;
            }
            let mut p = Box::new(ChtrieEdge {
                next: None,
                from,
                sym,
                to: if self.idxptr != self.idxpool.len() as i32 {
                    *self.idxpool.pop_back().unwrap()
                } else {
                    self.idxmax
                },
            });
            if let Some(existing_edge) = self.etab.insert(h, p) {
                p.next = Some(existing_edge);
            } else {
                self.idxmax += 1;
            }
            return p.to;
        }

        -1
    }

    pub fn del(&mut self, from: i32, sym: i32) {
        let h = ((from as usize * self.alphsz as usize) + sym as usize) % self.ecap;
        if let Some(mut p) = self.etab.remove(&h) {
            while let Some(q) = p.next.take() {
                p = q;
            }
            self.idxpool.push_back(p.to);
        }
    }

    pub fn free(&mut self) {
        self.etab.clear();
        self.idxpool.clear();
    }
}

pub fn chtrie_walk(trie: &mut Chtrie, from: i32, sym: i32, creat: i32) -> i32 {
    trie.walk(from, sym, creat)
}

pub fn chtrie_del(trie: &mut Chtrie, from: i32, sym: i32) {
    trie.del(from, sym)
}
```