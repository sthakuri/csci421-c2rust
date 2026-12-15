use std::mem;
use std::vec::Vec;

#[derive(Debug, Default)]
pub struct ArgList {
    pub items: Vec<String>,
    pub position: usize,
    pub bufsize: usize,
}

#[derive(Debug, Default)]
pub struct Str {
    pub items: String,
    pub position: usize,
    pub bufsize: usize,
}

impl ArgList {
    pub fn append(&mut self, item: String) {
        if self.position >= self.bufsize {
            if self.bufsize == 0 {
                self.bufsize = 16;
            } else {
                self.bufsize *= 2;
            }
            self.items.reserve(self.bufsize);
        }
        self.items.push(item);
        self.position += 1;
    }
}

impl Str {
    pub fn append(&mut self, ch: char) {
        self.items.push(ch);
    }
}

pub fn get_args(l: &ArgList) -> Vec<String> {
    l.items.clone()
}

pub fn get_string(s: &Str) -> String {
    let mut result = s.items.clone();
    result.push('\0');
    result.shrink_to_fit();
    result
}

pub fn destroy_args(args: Vec<String>) {
    mem::drop(args);
}
