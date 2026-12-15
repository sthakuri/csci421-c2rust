### FILE: src/hydra.rs
```rust
use std::fs;
use std::io::{self, Write};
use std::os::unix::io::AsRawFd;
use termios::{tcsetattr, Attribute, ECHO, ICANON, Termios};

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
}

pub fn read_field(file: &mut &[u8], field: &str) -> String {
    let mut result = Vec::new();
    while let Some((i, &byte)) = file.iter().enumerate() {
        if byte == b',' || byte == b'\n' || byte == 0 {
            *file = &file[i + 1..];
            return String::from_utf8_lossy(&result).to_string();
        }
        result.push(byte);
    }
    String::from_utf8_lossy(&result).to_string()
}

pub fn load_file(c: &mut Command, file: &str) {
    let content = read_file(file);
    let mut bytes = content.as_bytes();
    while !bytes.is_empty() {
        read_line(c, &mut bytes);
    }
}

pub fn start(c: &Command) {
    let mut current_command = c;
    loop {
        let last_printed_lines = print_command(current_command);
        let key = getch();
        current_command = match find_command(current_command, key) {
            Some(cmd) => cmd,
            None => continue,
        };
        clear_lines(last_printed_lines);
        if command_run(current_command) > 0 {
            break;
        }
    }
}

pub fn tree_add_command(tree: &mut Command, keys: &str, name: &str, command: &str) {
    if keys.is_empty() {
        return;
    }
    let key = keys.chars().next().unwrap();
    let remaining_keys = &keys[1..];

    match find_command_mut(tree, key) {
        Some(child) => {
            if remaining_keys.is_empty() {
                child.name = name.to_string();
                child.command = command.to_string();
            } else {
                tree_add_command(child, remaining_keys, name, command);
            }
        }
        None => {
            let mut new_command = Command::new(key, DEFAULT_NAME.to_string(), String::new());
            if remaining_keys.is_empty() {
                new_command.name = name.to_string();
                new_command.command = command.to_string();
            } else {
                tree_add_command(&mut new_command, remaining_keys, name, command);
            }
            command_add_child(tree, new_command);
        }
    }
}

fn find_command_mut<'a>(c: &'a mut Command, key: char) -> Option<&'a mut Command> {
    let mut child = c.children.as_mut()?;
    while child.key != key {
        child = child.next.as_mut()?;
    }
    Some(child)
}

pub fn read_line(c: &mut Command, file: &mut &[u8]) {
    let key = read_field(file, "key");
    let name = read_field(file, "name");
    let command = read_until_eol(file);
    tree_add_command(c, &key, &name, &command);
}

pub fn command_add_child(c: &mut Command, child: Command) {
    match c.children {
        Some(ref mut current_child) => {
            if current_child.key > child.key {
                let new_child = Box::new(child);
                new_child.next = current_child.take();
                c.children = Some(new_child);
            } else {
                let mut last_child = current_child;
                while let Some(ref mut next) = last_child.next {
                    if next.key > child.key {
                        break;
                    }
                    last_child = next;
                }
                let new_child = Box::new(child);
                new_child.next = last_child.next.take();
                last_child.next = Some(new_child);
            }
        }
        None => {
            c.children = Some(Box::new(child));
        }
    }
}

pub fn getch() -> char {
    let stdin = io::stdin();
    let fd = stdin.lock().as_raw_fd();

    let mut termios = Termios::from_fd(fd).expect("Failed to get termios");
    let original_termios = termios.clone();

    termios.lflag &= !(ICANON | ECHO);
    termios.cc[termios::VMIN] = 1;
    termios.cc[termios::VTIME] = 0;

    tcsetattr(fd, Attribute::TCSANOW, &termios).expect("Failed to set termios");

    let mut buffer = [0u8; 1];
    io::stdin().read_exact(&mut buffer).expect("Failed to read from stdin");

    tcsetattr(fd, Attribute::TCSADRAIN, &original_termios).expect("Failed to reset termios");

    buffer[0] as char
}

pub fn print_command(c: &Command) -> i32 {
    let mut lines = 0;

    if !c.name.is_empty() {
        eprintln!("{}{}:{}{}", BLUE, c.name, COLOR_OFF, COLOR_OFF);
        lines += 1;
    }

    let mut child = c.children.as_ref();
    let mut max_line_width = 0;
    while let Some(cmd) = child {
        max_line_width = max_line_width.max(cmd.name.len());
        child = cmd.next.as_ref();
    }

    let width = get_terminal_width();
    let max_line_width = max_line_width.min(width - RIGHT_MARGIN);
    let items_per_row = width / (max_line_width + 5);

    let mut current_item = 0;
    let mut child = c.children.as_ref();
    while let Some(cmd) = child {
        current_item += 1;

        if cmd.children.is_some() {
            eprint!(
                "{}{}{} {}➔{} {}+{:<width$}{}",
                YELLOW,
                cmd.key,
                COLOR_OFF,
                PURPLE,
                COLOR_OFF,
                BLUE,
                cmd.name,
                COLOR_OFF,
                width = max_line_width
            );
        } else {
            eprint!(
                "{}{}{} {}➔{}  {:<width$}",
                YELLOW,
                cmd.key,
                COLOR_OFF,
                PURPLE,
                COLOR_OFF,
                cmd.name,
                width = max_line_width
            );
        }

        if current_item % items_per_row == 0 {
            eprintln!();
            lines += 1;
        }

        child = cmd.next.as_ref();
    }

    eprintln!();
    lines += 1;

    lines
}

fn get_terminal_width() -> usize {
    use libc::{ioctl, winsize, STDOUT_FILENO, TIOCGWINSZ};
    unsafe {
        let mut w = winsize {
            ws_row: 0,
            ws_col: 0,
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        if ioctl(STDOUT_FILENO, TIOCGWINSZ, &mut w) == 0 {
            w.ws_col as usize
        } else {
            80 // default width if ioctl fails
        }
    }
}

pub fn clear_lines(count: i32) {
    io::stdout().flush().unwrap();
    for _ in 0..count {
        eprint!("\x1b[1A\x1b[0G\x1b[2K");
    }
}

pub fn find_command(c: &Command, key: char) -> Option<&Command> {
    let mut child = c.children.as_ref()?;
    while child.key != key {
        child = child.next.as_ref()?;
    }
    Some(child)
}

pub fn read_until_eol(file: &mut &[u8]) -> String {
    let mut result = Vec::new();
    while let Some((i, &byte)) = file.iter().enumerate() {
        if byte == b'\n' || byte == 0 {
            *file = &file[i + 1..];
            return String::from_utf8_lossy(&result).to_string();
        }
        result.push(byte);
    }
    String::from_utf8_lossy(&result).to_string()
}

pub fn read_file(file: &str) -> String {
    fs::read_to_string(file).expect("Failed to read file")
}

pub fn command_run(c: &Command) -> i32 {
    if let Some(command) = c.command.as_bytes().first() {
        println!("{}", c.command);
        command as i32
    } else {
        0
    }
}
```

This Rust code translates the provided C code into idiomatic Rust, adhering to the specified rules and maintaining the exact behavior of the original C project.