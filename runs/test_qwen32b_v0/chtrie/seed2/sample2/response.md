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
        let max_int = i32::MAX as usize;
        if MIN(max_int, SZ_MAX) - (n-1) < (n-1) / 3 {
            return None;
        }
        let ecap = (n-1) + (n-1)/3;
        let mut idxpool = VecDeque::with_capacity(n);
        for i in 1..n as i32 {
            idxpool.push_back(i);
        }

        Some(Chtrie {
            etab: vec![None; ecap],
            idxpool,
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
        // However, we can clear the vectors to release the memory.
        self.etab.clear();
        self.idxpool.clear();
    }
}

pub fn chtrie_walk(trie: &mut Chtrie, from: i32, sym: i32, creat: i32) -> i32 {
    let h = ((from as usize * trie.alphsz as usize) + sym as usize) % trie.ecap as usize;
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
        let to = if trie.idxptr > 0 {
            trie.idxptr -= 1;
            trie.idxpool[trie.idxptr as usize]
        } else {
            let new_idx = trie.idxmax;
            trie.idxmax += 1;
            new_idx
        };

        let new_edge = Box::new(ChtrieEdge {
            next: trie.etab[h].take(),
            from,
            sym,
            to,
        });
        trie.etab[h] = Some(new_edge);
        return to;
    }
    -1
}

pub fn chtrie_del(trie: &mut Chtrie, from: i32, sym: i32) {
    let h = ((from as usize * trie.alphsz as usize) + sym as usize) % trie.ecap as usize;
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

This Rust code translates the C code into safe, idiomatic Rust, adhering to the rules provided. It uses `VecDeque` for the index pool to allow efficient push and pop operations, and it avoids using `unsafe` code. The `MIN` function is implemented to match the behavior of the C macro.