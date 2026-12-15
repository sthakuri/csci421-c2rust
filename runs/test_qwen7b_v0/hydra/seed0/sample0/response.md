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
}

fn read_field(file: &mut &[u8], field: &str) -> String {
    let mut result = String::new();
    while !file.is_empty() && **file != b',' && **file != b'\n' && **file != 0 {
        result.push(**file as char);
        *file = &file[1..];
    }

    if result.trim_end().is_empty() {
        panic!("Found incorrect end after {}, found: {}", field, **file as char);
    }

    *file = &file[1..];
    result
}

fn load_file(c: &mut Command, file: &str) {
    let content = read_file(file);
    let mut file_bytes = content.as_bytes();

    while !file_bytes.is_empty() {
        read_line(c, &mut file_bytes);
    }
}

fn start(c: &Command) {
    let mut current = Some(c);
    while let Some(cmd) = current {
        let last_printed_lines = print_command(&cmd);

        let key = getch();
        current = match find_command(cmd, key) {
            Some(next_cmd) => Some(next_cmd),
            None => break,
        };

        clear_lines(last_printed_lines);
        if command_run(current.unwrap()) > 0 {
            return;
        }
    }
}

fn tree_add_command(tree: &mut Command, keys: &str, name: &str, command: &str) {
    let mut current = Some(tree);
    let mut chars = keys.chars();

    while let Some(key) = chars.next() {
        if let Some(child) = find_command(current.unwrap(), key) {
            current = Some(child);
        } else {
            let new_command = Box::new(Command::new(key, DEFAULT_NAME.to_string(), "".to_string()));
            command_add_child(current.unwrap(), *new_command);
            current = Some(new_command.as_ref());
        }
    }

    if let Some(mut current) = current {
        current.name = name.to_string();
        current.command = command.to_string();
    }
}

fn read_line(c: &mut Command, file: &mut &[u8]) {
    let key = read_field(file, "key");
    let name = read_field(file, "name");
    let command = read_until_eol(file);

    tree_add_command(c, key.as_str(), name.as_str(), command.as_str());
}

fn command_add_child(c: &mut Command, child: Command) {
    let child_boxed = Box::new(child);
    if let Some(ref mut children) = c.children {
        let mut current = children;
        while let Some(ref mut next) = current.next {
            if next.key > child_boxed.key {
                child_boxed.next = current.next.take();
                current.next.replace(*child_boxed);
                return;
            }
            current = next;
        }
        current.next.replace(*child_boxed);
    } else {
        c.children.replace(*child_boxed);
    }
}

fn getch() -> char {
    let mut termios = termios::Termios::from_fd(0).unwrap();
    termios.c_lflag &= !(termios::ICANON | termios::ECHO);
    termios.c_cc[termios::VMIN] = 1;
    termios.c_cc[termios::VTIME] = 0;
    termios::tcsetattr(0, termios::TCSANOW, &termios).unwrap();

    let mut buf = [0; 1];
    std::io::stdin().read_exact(&mut buf).unwrap();

    termios.c_lflag |= (termios::ICANON | termios::ECHO);
    termios::tcsetattr(0, termios::TCSANOW, &termios).unwrap();

    buf[0] as char
}

fn print_command(c: &Command) -> i32 {
    let terminal_size = termios::Winsize {
        ws_row: 0,
        ws_col: 0,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    termios::ioctl(2, termios::TIOCGWINSZ, &mut terminal_size).unwrap();
    let width = terminal_size.ws_col;

    let mut lines = 0;

    if !c.name.is_empty() {
        eprintln!("{}:{}{}", BLUE, c.name, COLOR_OFF);
        lines += 1;
    }

    let mut max_line_width = 0;
    let mut current = c.children.as_ref();
    while let Some(child) = current {
        let line_width = child.name.len();
        if line_width > max_line_width {
            max_line_width = line_width;
        }
        current = child.next.as_ref();
    }

    max_line_width += RIGHT_MARGIN;
    if max_line_width > width {
        max_line_width = width;
    }

    let items_per_row = width / (max_line_width + 5);

    let mut current = c.children.as_ref();
    let mut current_item = 0;
    while let Some(child) = current {
        current_item += 1;

        let arrow_color = if child.children.is_some() { YELLOW } else { PURPLE };
        eprint!(
            "{}{} {}➔{}\n",
            arrow_color,
            child.key,
            COLOR_OFF,
            child.name
        );

        if current_item % items_per_row == 0 {
            eprintln!("\n");
            lines += 1;
        }

        current = child.next.as_ref();
    }

    eprintln!("\n");
    lines += 1;

    lines
}

fn clear_lines(count: i32) {
    for _ in 0..count {
        eprint!("\x1b[A\r\x1b[2K");
    }
}

fn find_command(c: &Command, key: char) -> Option<&Command> {
    let mut current = c.children.as_ref();
    while let Some(child) = current {
        if child.key == key {
            return Some(child);
        }
        current = child.next.as_ref();
    }
    None
}

fn read_until_eol(file: &mut &[u8]) -> String {
    let mut result = String::new();
    while !file.is_empty() && **file != b'\n' && **file != 0 {
        result.push(**file as char);
        *file = &file[1..];
    }

    if result.trim_end().is_empty() {
        *file = &file[1..]; // Consume newline or zero terminator
    }

    result
}

fn read_file(file: &str) -> String {
    let mut content = String::new();
    std::fs::read_to_string(file).expect(&format!("Failed to open file {}", file));
    content
}

fn command_run(c: &Command) -> i32 {
    if let Some(command) = c.command.strip_prefix("echo ") {
        println!("{}", command);
        1
    } else {
        0
    }
}
```