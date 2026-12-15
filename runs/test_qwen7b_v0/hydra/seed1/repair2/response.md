### FILE: src/hydra.rs
```rust
use std::collections::HashMap;
use std::fmt::Write;
use std::io::{self, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::thread;
use termion::color::*;
use termion::cursor::*;
use termion::event::Key;
use termion::input::TermRead;
use termion::raw::IntoRawMode;

pub const RED: &str = "\x1b[0;31m";
pub const WHITE: &str = "\x1b[0;37m";
pub const COLOR_OFF: &str = "\x1b[0m";
pub const PURPLE: &str = "\x1b[0;35m";
pub const GREEN: &str = "\x1b[0;32m";
pub const YELLOW: &str = "\x1b[0;33m";
pub const BLUE: &str = "\x1b[0;34m";
pub const RIGHT_MARGIN: usize = 5;
pub const CYAN: &str = "\x1b[0;36m";
pub const DEFAULT_NAME: &str = "unnamed";

#[derive(Debug)]
struct Node {
    key: char,
    name: String,
    command: String,
    children: HashMap<char, Arc<Mutex<Node>>>,
    parent: Option<Arc<Mutex<Node>>>,
}

impl Node {
    fn new(key: char, name: String, command: String) -> Self {
        Node {
            key,
            name,
            command,
            children: HashMap::new(),
            parent: None,
        }
    }

    fn run(&self) -> i32 {
        if let Some(command) = self.command.as_str().as_bytes() {
            io::stdout().write_all(command).unwrap();
            io::stdout().flush().unwrap();
        }
        0
    }

    fn add_child(&mut self, mut child: Node) {
        child.parent.replace(Arc::new(Mutex::new(self.clone())));
        self.children.insert(child.key, Arc::new(Mutex::new(child)));
    }

    fn find(&self, key: char) -> Option<Arc<Mutex<Node>>> {
        self.children.get(&key).cloned()
    }

    fn print(&self, depth: usize) -> String {
        let mut result = String::new();
        write!(&mut result, "{}{}:{}{}\n", repeat(' ').take(depth), BLUE, self.name, COLOR_OFF).unwrap();
        for (_, child) in &self.children {
            result.push_str(&child.lock().unwrap().print(depth + 2));
        }
        result
    }

    fn clear_lines(&self, lines: usize) {
        for _ in 0..lines {
            eprint!("{}\x1B[K", MoveUp(1));
        }
    }
}

pub struct Hydrax {
    root: Arc<Mutex<Node>>,
    current: Arc<Mutex<Node>>,
}

impl Hydrax {
    pub fn new(root_key: char, root_name: String, root_command: String) -> Self {
        let root = Arc::new(Mutex::new(Node::new(root_key, root_name, root_command)));
        Hydrax {
            root: root.clone(),
            current: root,
        }
    }

    pub fn run(&self) {
        loop {
            let lines = self.current.lock().unwrap().print(0).chars().filter(|c| *c == '\n').count() as i32;
            eprint!("{}", self.current.lock().unwrap().print(0));
            self.current.lock().unwrap().clear_lines(lines);
            match self.read_char() {
                Ok(Key::Char(key)) => {
                    if let Some(child) = self.current.lock().unwrap().find(key) {
                        self.current.replace(child.clone());
                    }
                },
                Err(_) => break,
            }
            if self.current.lock().unwrap().run() > 0 {
                break;
            }
        }
    }

    fn read_char(&self) -> io::Result<Key> {
        let mut stdin = io::stdin().into_raw_mode()?;
        let event = stdin.events().next().transpose()?.unwrap();
        stdin.reset_mode()?;
        Ok(event)
    }

    pub fn load_file(&mut self, path: &Path) {
        let content = std::fs::read_to_string(path).expect("Failed to open file");
        let mut chars = content.chars().peekable();
        while chars.peek().is_some() {
            self.parse_line(&mut chars);
        }
    }

    fn parse_line(&mut self, chars: &mut std::iter::Peekable<std::str::Chars>) {
        let mut key = String::new();
        while let Some(&ch) = chars.peek() {
            if ch == ',' || ch == '\n' || ch == 0 {
                break;
            }
            key.push(ch);
            chars.next();
        }

        let mut name = String::new();
        while let Some(&ch) = chars.peek() {
            if ch == ',' || ch == '\n' || ch == 0 {
                break;
            }
            name.push(ch);
            chars.next();
        }

        let mut command = String::new();
        while let Some(&ch) = chars.peek() {
            if ch == '\n' || ch == 0 {
                break;
            }
            command.push(ch);
            chars.next();
        }

        if key.len() == 1 {
            if let Some(child) = self.current.lock().unwrap().find(key.chars().next().unwrap()) {
                child.lock().unwrap().name = name;
                child.lock().unwrap().command = command;
            } else {
                self.current.lock().unwrap().add_child(Node::new(
                    key.chars().next().unwrap(),
                    name,
                    command,
                ));
            }
        } else {
            let mut current = self.root.clone();
            for k in key.chars() {
                if let Some(child) = current.lock().unwrap().find(k) {
                    current = child.clone();
                } else {
                    current.lock().unwrap().add_child(Node::new(k, DEFAULT_NAME.to_string(), "".to_string()));
                    current = current.lock().unwrap().find(k).unwrap();
                }
            }

            current.lock().unwrap().add_child(Node::new(
                key.chars().next().unwrap(),
                name,
                command,
            ));
        }
    }
}
```

### FILE: Cargo.toml
```toml
[package]
name = "hydrax"
version = "0.1.0"
edition = "2018"

[dependencies]
termion = "1.5.6"
```

### FILE: src/main.rs
```rust
mod hydra;

fn main() {
    let mut hydrax = hydra::Hydrax::new('a', "root".to_string(), "echo 'Root'".to_string());
    hydrax.load_file(Path::new("commands.txt"));
    hydrax.run();
}
```

### FILE: commands.txt
```
a,home,echo 'Home'
ab,about,echo 'About'
abc,contact,echo 'Contact'
```