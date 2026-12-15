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
        let n = if n < 1 { 1 } else { n };
        let m = if m < 1 { 1 } else { m };

        if n > i32::MAX as usize || m > i32::MAX as usize {
            return None;
        }

        if MIN(i32::MAX as usize, SZ_MAX) - (n - 1) < (n - 1) / 3 {
            return None;
        }

        let ecap = (n - 1) + (n - 1) / 3;
        Some(Chtrie {
            etab: vec![vec![None; ecap]; ecap],
            idxpool: (1..n).collect(),
            idxptr: 1,
            idxmax: n as i32,
            maxn: n as i32,
            alphsz: m as i32,
            ecap: ecap as i32,
        })
    }

    pub fn walk(&mut self, from: i32, sym: i32, creat: i32) -> i32 {
        let h = (from as u64 * self.alphsz as u64 + sym as u64) % self.ecap as u64;
        let h = h as usize;

        for p in self.etab[h].iter() {
            if let Some(edge) = p {
                if edge.from == from && edge.sym == sym {
                    return edge.to;
                }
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
            to: if self.idxptr == 0 {
                self.idxmax
            } else {
                self.idxptr -= 1;
                self.idxpool[self.idxptr as usize]
            },
        });

        if let Some(ref mut edges) = self.etab[h] {
            p.next = edges.pop_back();
            edges.push_back(Some(p));
        }

        p.to
    }

    pub fn del(&mut self, from: i32, sym: i32) {
        let h = (from as u64 * self.alphsz as u64 + sym as u64) % self.ecap as u64;
        let h = h as usize;

        let mut p = &mut self.etab[h][0];
        while let Some(edge) = p {
            if edge.from == from && edge.sym == sym {
                *edge = self.idxpool.pop_front().unwrap_or_else(|| {
                    unreachable!("There should always be space in idxpool")
                });
                return;
            }
            p = &mut edge.next.as_mut().map(|e| &mut **e).unwrap_or(&mut self.etab[h][0]);
        }
    }

    pub fn free(&mut self) {
        for row in self.etab.iter_mut() {
            for mut edge in row.drain(..).filter_map(|opt| opt.take()) {
                while let Some(next_edge) = edge.next.take() {
                    edge = next_edge;
                }
            }
        }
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

fn MIN(x: usize, y: usize) -> usize {
    if x < y { x } else { y }
}
```