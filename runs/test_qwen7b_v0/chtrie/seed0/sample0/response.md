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
    pub etab: Vec<Vec<Option<Box<ChtrieEdge>>>>,
    pub idxpool: VecDeque<i32>,
    pub idxptr: i32,
    pub idxmax: i32,
    pub maxn: i32,
    pub alphsz: i32,
    pub ecap: i32,
}

impl Chtrie {
    pub fn new(n: usize, m: usize) -> Option<Self> {
        if n < 1 { n = 1; }
        if m < 1 { m = 1; }
        if n > i32::MAX as usize || m > i32::MAX as usize {
            return None;
        }
        let ecap = (n - 1) + (n - 1) / 3;
        if MIN(i32::MAX, SZ_MAX as i32) - (n - 1) as i32 < (n - 1) as i32 / 3 {
            return None;
        }

        let mut etab = vec![vec![None; ecap]; m as usize];
        let idxpool = VecDeque::with_capacity(n);
        let idxptr = 1;
        let idxmax = 1;
        Some(Chtrie {
            etab,
            idxpool,
            idxptr,
            idxmax,
            maxn: n as i32,
            alphsz: m as i32,
            ecap: ecap as i32,
        })
    }

    pub fn walk(&mut self, from: i32, sym: i32, creat: i32) -> i32 {
        let h = ((from as u64 * self.alphsz as u64 + sym as u64) % self.ecap as u64) as usize;
        for edge in self.etab[sym as usize][h].iter() {
            if edge.as_ref().unwrap().from == from && edge.as_ref().unwrap().sym == sym {
                return edge.as_ref().unwrap().to;
            }
        }

        if creat == 0 {
            return -1;
        }

        if self.idxptr == 0 && self.idxmax >= self.maxn {
            return -1;
        }

        let mut p = Box::new(ChtrieEdge {
            next: None,
            from,
            sym,
            to: if self.idxptr != 0 {
                *self.idxptr -= 1;
                self.idxpool[*self.idxptr]
            } else {
                self.idxmax += 1;
                self.idxmax - 1
            },
        });

        if self.idxptr != 0 {
            p.next = self.etab[sym as usize][h].pop_back();
        }

        self.etab[sym as usize][h].push_back(Some(p));
        self.etab[sym as usize][h].back().as_ref().unwrap().to
    }

    pub fn del(&mut self, from: i32, sym: i32) {
        let h = ((from as u64 * self.alphsz as u64 + sym as u64) % self.ecap as u64) as usize;
        let mut p = self.etab[sym as usize][h].pop_front();
        while let Some(edge) = p.take() {
            if edge.as_ref().unwrap().from == from && edge.as_ref().unwrap().sym == sym {
                self.idxpool.push_back(edge.as_ref().unwrap().to);
                break;
            }
            p = edge.as_mut().unwrap().next.take();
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

fn MIN(a: i32, b: i32) -> i32 {
    if a < b { a } else { b }
}
```

This Rust implementation follows the structure and behavior of the original C code as closely as possible while adhering to Rust's safety guarantees. The `Chtrie` struct represents the trie, and methods are provided to allocate, manipulate, and free the trie. The `walk`, `del`, and `free` methods are implemented to match the corresponding functionality in the C code.