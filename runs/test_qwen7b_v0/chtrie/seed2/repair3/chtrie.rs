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
    pub idxptr: usize,
    pub idxmax: i32,
    pub maxn: i32,
    pub alphsz: i32,
    pub ecap: usize,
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
        let ecap = (maxn as usize - 1) + (maxn as usize - 1) / 3;

        if ecap > (i32::MAX - (maxn as i32 - 1)) as usize {
            return None;
        }

        let etab = vec![vec![None; ecap]; alphsz as usize];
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
        if let Some(edges) = self.etab.get_mut(sym as usize) {
            for edge in edges[h].iter() {
                if let Some(edge) = edge {
                    if edge.from == from && edge.sym == sym {
                        return edge.to;
                    }
                }
            }
        }
        if creat == 0 {
            return -1;
        }

        if self.idxptr == self.idxpool.len() {
            if self.idxmax >= self.maxn {
                return -1;
            }
            self.idxpool.push_back(self.idxmax);
            self.idxmax += 1;
        }

        let to = self.idxpool.pop_back().unwrap();

        if let Some(edges) = self.etab.get_mut(sym as usize) {
            edges[h].push(Some(Box::new(ChtrieEdge {
                next: None,
                from,
                sym,
                to,
            })));
        }

        to
    }

    pub fn del(&mut self, from: i32, sym: i32) {
        let h = ((from as u64 * self.alphsz as u64 + sym as u64) % self.ecap as u64) as usize;
        if let Some(edges) = self.etab.get_mut(sym as usize) {
            if let Some(edge) = edges[h].iter_mut().find(|e| e.is_some() && (**e).from == from && (**e).sym == sym) {
                *edge = None;
                self.idxpool.push_back(edge.unwrap().as_ref().unwrap().to);
            }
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
