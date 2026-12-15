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
        let maxn = n as i32;
        let alphsz = m as i32;
        let etab = vec![vec![None; ecap]; ecap];
        let idxpool = (1..maxn).collect();
        let idxptr = 0;
        let idxmax = maxn;
        Some(Chtrie {
            etab,
            idxpool,
            idxptr,
            idxmax,
            maxn,
            alphsz,
            ecap,
        })
    }

    pub fn walk(&mut self, from: i32, sym: i32, creat: i32) -> i32 {
        let h = ((from as usize * self.alphsz as usize + sym as usize) % self.ecap as usize) as u64;
        let h = h as usize;

        for p in &self.etab[h] {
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
            to: if self.idxptr > 0 {
                *self.idxptr -= 1;
                *self.idxptr
            } else {
                self.idxmax
            },
        });

        p.next = self.etab[h].pop().unwrap_or(None);
        self.etab[h].push(Some(p));

        return self.etab[h][self.etab[h].len() - 1].as_ref().unwrap().to;
    }

    pub fn del(&mut self, from: i32, sym: i32) {
        let h = ((from as usize * self.alphsz as usize + sym as usize) % self.ecap as usize) as u64;
        let h = h as usize;

        for (i, p) in self.etab[h].iter_mut().enumerate() {
            if let Some(edge) = p {
                if edge.from == from && edge.sym == sym {
                    *p = edge.next.take();
                    self.idxpool.push_back(edge.to);
                    break;
                }
            }
        }
    }

    pub fn free(&mut self) {
        for row in &self.etab {
            while let Some(mut edge) = row.pop() {
                while let Some(next) = edge.next.take() {
                    edge = next;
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
```
This Rust implementation closely mirrors the behavior of the provided C code while adhering to the rules specified.