### FILE: src/hydra.rs

```rust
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

pub struct Command {
    pub key: char,
    pub name: String,
    pub command: String,
    pub children: Option<Box<Command>>,
    pub next: Option<Box<Command>>,
}

impl Command {
    pub fn new(key: char, name: String, command: String) -> Self {
        Command {
            key,
            name,
            command,
            children: None,
            next: None,
        }
    }

    pub fn add_child(&mut self, child: Command) {
        let mut current = self.children.as_mut();
        loop {
            match current {
                Some(cmd) => {
                    if cmd.key > child.key {
                        child.next = Some(Box::new(*cmd));
                        *cmd = child;
                        break;
                    } else if cmd.next.is_none() {
                        cmd.next = Some(Box::new(child));
                        break;
                    } else {
                        current = cmd.next.as_mut().map(|inner| inner);
                    }
                }
                None => {
                    self.children = Some(Box::new(child));
                    break;
                }
            }
        }
    }

    pub fn run(&self) -> i32 {
        if let Some(command) = self.command.as_str() {
            println!("{}", command);
            return 1;
        }
        0
    }

    pub fn find(&self, key: char) -> Option<&Self> {
        if self.key == key {
            Some(self)
        } else if let Some(ref children) = self.children {
            children.find(key)
        } else {
            None
        }
    }

    pub fn add_tree_command(&mut self, keys: &str, name: &str, command: &str) {
        let mut parts = keys.chars();
        let first_key = parts.next().unwrap();

        if let Some(first_child) = self.find(first_key) {
            first_child.add_tree_command(parts.as_str(), name, command);
        } else {
            let mut new_child = Command::new(first_key, DEFAULT_NAME.to_string(), "".to_string());
            new_child.add_tree_command(parts.as_str(), name, command);
            self.add_child(new_child);
        }
    }

    pub fn print_command(&self) -> i32 {
        print_command_helper(self, 0, RIGHT_MARGIN);
        1
    }
}

fn print_command_helper(c: &Command, depth: usize, max_width: usize) -> i32 {
    let mut lines = 1;
    if !c.name.is_empty() {
        println!("{}{}:{}{}", RED, c.name, COLOR_OFF, COLOR_OFF);
    }
    let mut max_child_width = 0;
    if let Some(children) = c.children.as_ref() {
        let mut current = children.as_ref();
        while let Some(child) = current {
            let width = child.name.len();
            if width > max_child_width {
                max_child_width = width;
            }
            current = child.next.as_ref();
        }
    }
    let items_per_row = get_items_per_row(depth, max_child_width + 5, std::io::stdout().lock().get_ref().columns().unwrap_or(80));
    let mut current_item = 0;
    if let Some(children) = c.children.as_ref() {
        let mut current = children.as_ref();
        while let Some(child) = current {
            current_item += 1;
            print!(
                "{}{} {}➔{} {}+{:width$}{},",
                if child.children.is_some() {
                    YELLOW
                } else {
                    YELLOW
                },
                child.key,
                COLOR_OFF,
                PURPLE,
                COLOR_OFF,
                BLUE,
                max_child_width,
                child.name,
                COLOR_OFF
            );
            if current_item % items_per_row == 0 {
                println!();
                lines += 1;
            }
            current = child.next.as_ref();
        }
    }
    println!();
    lines
}

fn get_items_per_row(depth: usize, item_width: usize, terminal_width: u16) -> usize {
    terminal_width / (item_width + 5 + depth as u16) as usize
}

pub fn read_field(file: &mut &[u8], field: &str) -> String {
    let mut result = String::new();
    while let Some(byte) = file.first().cloned() {
        *file = &file[1..];
        if byte == b',' || byte == b'\n' || byte == 0 {
            return result;
        }
        result.push(byte as char);
    }
    result
}

pub fn load_file(c: &mut Command, file: &str) {
    let content = read_file(file);
    let mut cursor = content.as_bytes();
    while !cursor.is_empty() {
        read_line(c, &mut cursor);
    }
}

pub fn start(c: &Command) {
    let mut current = Some(c);
    let mut last_printed_lines = 0;
    while let Some(cmd) = current {
        last_printed_lines = cmd.print_command();
        if let Some(next_cmd) = cmd.find(getch()) {
            clear_lines(last_printed_lines);
            if next_cmd.run() > 0 {
                return;
            }
            current = Some(next_cmd);
        } else {
            return;
        }
    }
}

pub fn tree_add_command(tree: &mut Command, keys: &str, name: &str, command: &str) {
    tree.add_tree_command(keys, name, command);
}

pub fn read_line(c: &mut Command, file: &mut &[u8]) {
    let key = read_field(file, "key");
    let name = read_field(file, "name");
    let command = read_until_eol(file);
    c.add_tree_command(&key, &name, &command);
}

pub fn command_add_child(c: &mut Command, child: Command) {
    c.add_child(child);
}

pub fn getch() -> char {
    r#try!(std::io::stdin().bytes().nth(0).map(|byte| byte.unwrap() as char)).unwrap_or('\0')
}

pub fn read_until_eol(file: &mut &[u8]) -> String {
    let mut result = String::new();
    while let Some(byte) = file.first().cloned() {
        *file = &file[1..];
        if byte == b'\n' || byte == 0 {
            return result;
        }
        result.push(byte as char);
    }
    result
}

pub fn read_file(file: &str) -> String {
    std::fs::read_to_string(file).expect("Failed to open file")
}

pub fn command_run(c: &Command) -> i32 {
    c.run()
}

pub fn clear_lines(count: i32) {
    for _ in 0..count {
        print!("\x1B[1A\x1B[K");
    }
}
```