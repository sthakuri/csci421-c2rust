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
    pub fn new(n: usize, mut m: usize) -> Option<Self> {
        if n < 1 { m = 1; }
        if m < 1 { m = 1; }
        if n > i32::MAX as usize || m > i32::MAX as usize {
            return None;
        }
        let ecap = (n - 1) + (n - 1) / 3;
        if MIN(i32::MAX as usize, SZ_MAX) - (n - 1) < (n - 1) / 3 {
            return None;
        }

        Some(Chtrie {
            etab: vec![None; ecap],
            idxpool: VecDeque::with_capacity(n),
            idxptr: 0,
            idxmax: 1,
            maxn: n as i32,
            alphsz: m as i32,
            ecap: ecap as i32,
        })
    }

    pub fn walk(&mut self, from: i32, sym: i32, creat: i32) -> i32 {
        chtrie_walk(self, from, sym, creat)
    }

    pub fn del(&mut self, from: i32, sym: i32) {
        chtrie_del(self, from, sym)
    }

    pub fn free(&mut self) {
        // In Rust, memory management is handled automatically, so we don't need to manually free memory.
        // However, we can clear the data structures if needed.
        self.etab.clear();
        self.idxpool.clear();
        self.idxptr = 0;
        self.idxmax = 1;
    }
}

pub fn chtrie_walk(trie: &mut Chtrie, from: i32, sym: i32, creat: i32) -> i32 {
    let h = (from as usize * trie.alphsz as usize + sym as usize) % trie.ecap as usize;
    let mut p = trie.etab[h].as_mut();

    while let Some(edge) = p {
        if edge.from == from && edge.sym == sym {
            return edge.to;
        }
        p = edge.next.as_mut();
    }

    if creat != 0 {
        if trie.idxptr == 0 && trie.idxmax >= trie.maxn {
            return -1;
        }

        let new_edge = Box::new(ChtrieEdge {
            next: trie.etab[h].take(),
            from,
            sym,
            to: if trie.idxptr > 0 {
                trie.idxpool.pop_back().unwrap()
            } else {
                let val = trie.idxmax;
                trie.idxmax += 1;
                val
            },
        });

        trie.etab[h] = Some(new_edge);
        return trie.etab[h].as_ref().unwrap().to;
    }

    -1
}

pub fn chtrie_del(trie: &mut Chtrie, from: i32, sym: i32) {
    let h = (from as usize * trie.alphsz as usize + sym as usize) % trie.ecap as usize;
    let mut prev: Option<&mut Box<ChtrieEdge>> = None;
    let mut current = trie.etab[h].as_mut();

    while let Some(edge) = current {
        if edge.from == from && edge.sym == sym {
            if let Some(prev_edge) = prev {
                prev_edge.next = edge.next.take();
            } else {
                trie.etab[h] = edge.next.take();
            }
            trie.idxpool.push_back(edge.to);
            return;
        }
        prev = current;
        current = current.unwrap().next.as_mut();
    }
}

fn MIN(x: usize, y: usize) -> usize {
    if x < y { x } else { y }
}
```

This Rust implementation mirrors the behavior of the provided C code while adhering to Rust's safety guarantees and idioms. It uses `VecDeque` for the index pool to efficiently manage the reuse of indices. The `MIN` function is defined within the module to replicate the behavior of the macro used in the C code.