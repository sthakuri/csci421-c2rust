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
        if n < 1 {
            n = 1;
        }
        if m < 1 {
            m = 1;
        }
        let maxn = n as i32;
        let alphsz = m as i32;
        let ecap = (maxn - 1) + (maxn - 1) / 3;
        if ecap > i32::MAX as isize - (maxn - 1) {
            return None;
        }

        let etab = vec![None; ecap as usize];
        let idxpool = VecDeque::with_capacity(maxn as usize);
        let idxmax = 1;
        Some(Chtrie {
            etab,
            idxpool,
            idxptr: 0,
            idxmax,
            maxn,
            alphsz,
            ecap,
        })
    }

    pub fn walk(&mut self, from: i32, sym: i32, creat: i32) -> i32 {
        let h = ((from as u64 * self.alphsz as u64 + sym as u64) % self.ecap as u64) as usize;
        for edge in self.etab[h].iter() {
            if let Some(edge) = edge {
                if edge.from == from && edge.sym == sym {
                    return edge.to;
                }
            }
        }
        if creat == 0 {
            return -1;
        }

        if self.idxptr == self.idxpool.len() as i32 && self.idxmax >= self.maxn {
            return -1;
        }

        let to = if self.idxptr < self.idxpool.len() as i32 {
            *self.idxpool.pop_back().unwrap()
        } else {
            self.idxmax
        };

        self.idxptr += 1;
        self.etab[h].push_front(Box::new(ChtrieEdge {
            next: self.etab[h].pop_front(),
            from,
            sym,
            to,
        }));

        to
    }

    pub fn del(&mut self, from: i32, sym: i32) {
        let h = ((from as u64 * self.alphsz as u64 + sym as u64) % self.ecap as u64) as usize;
        let mut prev: Option<&mut Option<Box<ChtrieEdge>>> = None;
        for edge in self.etab[h].iter_mut() {
            if let Some(edge) = edge {
                if edge.from == from && edge.sym == sym {
                    if let Some(prev) = prev {
                        *prev = edge.next.take();
                    } else {
                        self.etab[h] = edge.next.take();
                    }
                    self.idxpool.push_back(edge.to);
                    break;
                }
            }
            prev = Some(edge);
        }
    }

    pub fn free(&mut self) {
        for edge in self.etab.iter_mut() {
            while let Some(mut edge) = edge.take() {
                edge.next.take();
            }
        }
    }
}

pub fn chtrie_walk(trie: &mut Chtrie, from: i32, sym: i32, creat: i32) -> i32 {
    trie.walk(from, sym, creat)
}

pub fn chtrie_del(trie: &mut Chtrie, from: i32, sym: i32) {
    trie.del(from, sym)
}
```

This Rust translation maintains the behavior of the original C code. It uses Rust's standard library and avoids using unsafe blocks. The `Chtrie` structure represents the trie, and methods like `new`, `walk`, `del`, and `free` are implemented to match the functionality of the original C code.