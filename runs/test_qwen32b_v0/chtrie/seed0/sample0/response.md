### FILE: src/chtrie.rs
```rust
// Generated Rust Code
use std::collections::VecDeque;

pub const SZ_MAX: usize = usize::MAX;

// Struct Definitions
pub struct ChtrieEdge {
    pub next: Option<Box<ChtrieEdge>>,
    pub from: i32,
    pub sym: i32,
    pub to: i32,
}

pub struct Chtrie {
    pub etab: Vec<Option<Box<ChtrieEdge>>>,
    pub idxpool: VecDeque<i32>,
    pub idxptr: i32,
    pub idxmax: i32,
    pub maxn: i32,
    pub alphsz: i32,
    pub ecap: i32,
}

impl Chtrie {
    pub fn new(n: usize, m: usize) -> Option<Self> {
        let mut max_n = n.max(1) as i32;
        let mut max_m = m.max(1) as i32;

        if max_n > i32::MAX || max_m > i32::MAX {
            return None;
        }

        let ecap = (max_n - 1) + (max_n - 1) / 3;
        if ecap < 0 { // Check for overflow
            return None;
        }

        let mut etab = vec![None; ecap as usize];
        let mut idxpool = VecDeque::with_capacity(max_n as usize);
        for i in 1..max_n {
            idxpool.push_back(i);
        }

        Some(Chtrie {
            etab,
            idxpool,
            idxptr: 0,
            idxmax: 1,
            maxn: max_n,
            alphsz: max_m,
            ecap: ecap,
        })
    }

    pub fn walk(&mut self, from: i32, sym: i32, creat: i32) -> i32 {
        let h = ((from as usize * self.alphsz as usize) + sym as usize) % self.ecap as usize;

        let mut current = self.etab[h].as_mut();
        while let Some(edge) = current {
            if edge.from == from && edge.sym == sym {
                return edge.to;
            }
            current = edge.next.as_mut();
        }

        if creat != 0 {
            if self.idxptr == 0 && self.idxmax >= self.maxn {
                return -1;
            }

            let new_edge = Box::new(ChtrieEdge {
                next: self.etab[h].take(),
                from,
                sym,
                to: if self.idxptr > 0 {
                    self.idxpool.pop_front().unwrap()
                } else {
                    let res = self.idxmax;
                    self.idxmax += 1;
                    res
                },
            });

            self.etab[h] = Some(new_edge);
            return self.etab[h].as_ref().unwrap().to;
        }

        -1
    }

    pub fn del(&mut self, from: i32, sym: i32) {
        let h = ((from as usize * self.alphsz as usize) + sym as usize) % self.ecap as usize;

        let mut prev: Option<&mut Box<ChtrieEdge>> = None;
        let mut current = self.etab[h].as_mut();

        while let Some(edge) = current {
            if edge.from == from && edge.sym == sym {
                if let Some(p) = prev {
                    p.next = edge.next.take();
                } else {
                    self.etab[h] = edge.next.take();
                }
                self.idxpool.push_back(edge.to);
                return;
            }
            prev = current;
            current = edge.next.as_mut();
        }
    }

    pub fn free(&mut self) {
        // In Rust, memory is managed automatically, so we just need to clear the collections.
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

This Rust code mirrors the behavior of the provided C code while adhering to Rust's safety guarantees and idioms. The use of `Option<Box<ChtrieEdge>>` allows us to handle the linked list of edges safely without using raw pointers. The `VecDeque` is used for the index pool to allow efficient push and pop operations. Memory management is handled automatically by Rust, so there's no need for explicit free calls.