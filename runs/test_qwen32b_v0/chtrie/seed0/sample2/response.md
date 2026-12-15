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
        let mut n = n.max(1);
        let mut m = m.max(1);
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
        // In Rust, memory is managed automatically, so we don't need to explicitly free memory.
        // However, we can clear the structures if needed.
        self.etab.clear();
        self.idxpool.clear();
        self.idxptr = 0;
        self.idxmax = 1;
    }
}

pub fn chtrie_walk(trie: &mut Chtrie, from: i32, sym: i32, creat: i32) -> i32 {
    let h = (((from as usize) * trie.alphsz as usize) + sym as usize) % trie.ecap as usize;
    let mut current = trie.etab[h].as_mut();

    while let Some(edge) = current {
        if edge.from == from && edge.sym == sym {
            return edge.to;
        }
        current = edge.next.as_mut();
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
                trie.idxptr -= 1;
                trie.idxpool.pop_front().unwrap()
            } else {
                let idx = trie.idxmax;
                trie.idxmax += 1;
                idx
            },
        });

        trie.etab[h] = Some(new_edge);
        return trie.etab[h].as_ref().unwrap().to;
    }

    -1
}

pub fn chtrie_del(trie: &mut Chtrie, from: i32, sym: i32) {
    let h = (((from as usize) * trie.alphsz as usize) + sym as usize) % trie.ecap as usize;
    let mut current = trie.etab[h].as_mut();
    let mut prev: Option<&mut Box<ChtrieEdge>> = None;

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
        current = edge.next.as_mut();
    }
}

fn MIN(x: usize, y: usize) -> usize {
    if x < y { x } else { y }
}
```

This Rust code mirrors the behavior of the provided C code while adhering to Rust's safety and idioms. It uses `VecDeque` for efficient index management and handles memory automatically without explicit `free` calls.