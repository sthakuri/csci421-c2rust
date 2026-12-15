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
        let mut n = n;
        let mut m = m;
        if n < 1 {
            n = 1;
        }
        if m < 1 {
            m = 1;
        }
        if n > i32::MAX as usize || m > i32::MAX as usize {
            return None;
        }
        let ecap = (n - 1) + (n - 1) / 3;
        if MIN(i32::MAX as usize, SZ_MAX) - (n - 1) < (n - 1) / 3 {
            return None;
        }

        let etab = vec![None; ecap];
        let idxpool = VecDeque::with_capacity(n);
        let idxptr = 0;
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
        chtrie_walk(self, from, sym, creat)
    }

    pub fn del(&mut self, from: i32, sym: i32) {
        chtrie_del(self, from, sym)
    }

    pub fn free(&mut self) {
        // In Rust, memory is automatically managed by the allocator, so we don't need to manually free anything.
        // However, we clear the data structures to ensure no lingering references.
        self.etab.clear();
        self.idxpool.clear();
        self.idxptr = 0;
        self.idxmax = 1;
    }
}

pub fn chtrie_walk(trie: &mut Chtrie, from: i32, sym: i32, creat: i32) -> i32 {
    let h = ((from as usize * trie.alphsz as usize + sym as usize) % trie.ecap as usize) as i32;
    let mut current = trie.etab[h as usize].as_mut();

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
            next: trie.etab[h as usize].take(),
            from,
            sym,
            to: if trie.idxptr > 0 {
                let to = trie.idxpool.pop_front().unwrap();
                trie.idxptr -= 1;
                to
            } else {
                let to = trie.idxmax;
                trie.idxmax += 1;
                to
            },
        });
        trie.etab[h as usize] = Some(new_edge);
        return trie.etab[h as usize].as_ref().unwrap().to;
    }

    -1
}

pub fn chtrie_del(trie: &mut Chtrie, from: i32, sym: i32) {
    let h = ((from as usize * trie.alphsz as usize + sym as usize) % trie.ecap as usize) as i32;
    let mut prev: Option<&mut Box<ChtrieEdge>> = None;
    let mut current = trie.etab[h as usize].as_mut();

    while let Some(edge) = current {
        if edge.from == from && edge.sym == sym {
            if let Some(p) = prev {
                p.next = edge.next.take();
            } else {
                trie.etab[h as usize] = edge.next.take();
            }
            trie.idxpool.push_back(edge.to);
            trie.idxptr += 1;
            return;
        }
        prev = current;
        current = edge.next.as_mut();
    }
}

fn MIN(x: usize, y: usize) -> usize {
    if x < y {
        x
    } else {
        y
    }
}
```

This Rust code mirrors the behavior of the provided C code, ensuring that all operations on the trie are handled safely without using `unsafe`. The `VecDeque` is used for the index pool to efficiently manage available indices. The `MIN` function is implemented to handle the minimum calculation as done in the C code.