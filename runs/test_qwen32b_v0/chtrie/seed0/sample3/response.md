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
        let mut maxn = n as i32;
        let mut alphsz = m as i32;

        if maxn < 1 {
            maxn = 1;
        }
        if alphsz < 1 {
            alphsz = 1;
        }

        if maxn > i32::MAX as i32 || alphsz > i32::MAX as i32 {
            return None;
        }

        let ecap = (maxn - 1) + (maxn - 1) / 3;
        if (i32::MAX as usize - (maxn - 1)) < (maxn - 1) as usize / 3 {
            return None;
        }

        let etab = vec![None; ecap as usize];
        let idxpool: VecDeque<i32> = (1..maxn).rev().collect();
        Some(Chtrie {
            etab,
            idxpool,
            idxptr: 1,
            idxmax: 1,
            maxn,
            alphsz,
            ecap,
        })
    }

    pub fn walk(&mut self, from: i32, sym: i32, creat: i32) -> i32 {
        let h = ((from as usize * self.alphsz as usize + sym as usize) % self.ecap as usize) as i32;
        let mut current = &mut self.etab[h as usize];

        while let Some(edge) = current {
            if edge.from == from && edge.sym == sym {
                return edge.to;
            }
            current = &mut edge.next;
        }

        if creat != 0 {
            if self.idxpool.is_empty() && self.idxmax >= self.maxn {
                return -1;
            }

            let to = if !self.idxpool.is_empty() {
                self.idxptr -= 1;
                self.idxpool[self.idxptr as usize]
            } else {
                let new_idx = self.idxmax;
                self.idxmax += 1;
                new_idx
            };

            let new_edge = Box::new(ChtrieEdge {
                next: self.etab[h as usize].take(),
                from,
                sym,
                to,
            });

            self.etab[h as usize] = Some(new_edge);
            return to;
        }

        -1
    }

    pub fn del(&mut self, from: i32, sym: i32) {
        let h = ((from as usize * self.alphsz as usize + sym as usize) % self.ecap as usize) as i32;
        let mut current = &mut self.etab[h as usize];
        let mut prev: Option<&mut Box<ChtrieEdge>> = None;

        while let Some(edge) = current {
            if edge.from == from && edge.sym == sym {
                if let Some(prev_edge) = prev {
                    prev_edge.next = edge.next.take();
                } else {
                    *current = edge.next.take();
                }
                self.idxpool.push_back(edge.to);
                return;
            }
            prev = current;
            current = &mut edge.next;
        }
    }

    pub fn free(&mut self) {
        // In Rust, memory is automatically managed, so we don't need to manually free memory.
        // However, we can clear the structures to ensure no lingering references.
        self.etab.clear();
        self.idxpool.clear();
        self.idxptr = 1;
        self.idxmax = 1;
    }
}

pub fn chtrie_walk(trie: &mut Chtrie, from: i32, sym: i32, creat: i32) -> i32 {
    trie.walk(from, sym, creat)
}

pub fn chtrie_del(trie: &mut Chtrie, from: i32, sym: i32) {
    trie.del(from, sym)
}
```

This Rust code mirrors the behavior of the provided C code while adhering to Rust's safety and idioms. It uses `VecDeque` for the index pool to efficiently manage indices when deleting nodes. The `Chtrie` struct and its methods handle the allocation, walking, deletion, and freeing of the trie structure.