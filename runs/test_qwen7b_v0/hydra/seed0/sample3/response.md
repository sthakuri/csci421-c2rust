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
    let mut index = 0;
    while index < file.len() {
        match file[index] {
            b',' => break,
            b'\n' | b'\0' => {
                eprintln!("Found incorrect end after {}, found: {}", field, file[index] as char);
                std::process::exit(1);
            }
            _ => {}
        }
        index += 1;
    }
    let key = std::str::from_utf8(&file[..index]).unwrap().to_string();
    file.advance(index + 1);
    key
}

fn read_until_eol(file: &mut &[u8]) -> String {
    let mut index = 0;
    while index < file.len() {
        match file[index] {
            b'\n' | b'\0' => break,
            _ => {}
        }
        index += 1;
    }
    let value = std::str::from_utf8(&file[..index]).unwrap().to_string();
    file.advance(index + 1);
    value
}

fn read_line(c: &mut Command, file: &mut &[u8]) {
    let key = read_field(file, "key");
    let name = read_field(file, "name");
    let command = read_until_eol(file);
    tree_add_command(c, &key, &name, &command);
}

fn load_file(c: &mut Command, file: &str) {
    let content = read_file(file);
    let mut file_data = content.as_bytes();
    while !file_data.is_empty() {
        read_line(c, &mut file_data);
    }
}

fn start(c: &Command) {
    let mut current = Some(c);
    loop {
        if let Some(cmd) = current {
            let last_printed_lines = print_command(cmd);
            let key = getch();
            if let Some(new_cmd) = find_command(cmd, key) {
                current = Some(new_cmd);
                clear_lines(last_printed_lines);
                if command_run(new_cmd) > 0 {
                    return;
                }
            } else {
                eprintln!("Invalid command key: {}", key);
                std::process::exit(1);
            }
        } else {
            break;
        }
    }
}

fn tree_add_command(tree: &mut Command, keys: &str, name: &str, command: &str) {
    if let Some(child) = find_command(tree, keys.chars().next().unwrap()) {
        if keys.len() == 1 {
            child.name = name.to_string();
            child.command = command.to_string();
        } else {
            tree_add_command(child, &keys[1..], name, command);
        }
    } else {
        let mut new_child = Box::new(Command::new(keys.chars().next().unwrap(), name.to_string(), command.to_string()));
        if tree.children.is_none() {
            tree.children = Some(new_child);
        } else {
            let mut current = &mut tree.children;
            while let Some(next) = current {
                if next.key > new_child.key {
                    new_child.next = Some(next.clone());
                    *current = Some(new_child);
                    break;
                }
                if next.next.is_none() || next.next.unwrap().key > new_child.key {
                    new_child.next = next.next.take();
                    next.next = Some(new_child);
                    break;
                }
                current = &mut next.next;
            }
        }
    }
}

fn command_add_child(c: &mut Command, child: Command) {
    if c.children.is_none() {
        c.children = Some(Box::new(child));
    } else {
        let mut current = &mut c.children;
        while let Some(next) = current {
            if next.key > child.key {
                child.next = Some(next.clone());
                *current = Some(Box::new(child));
                break;
            }
            if next.next.is_none() || next.next.unwrap().key > child.key {
                child.next = next.next.take();
                next.next = Some(Box::new(child));
                break;
            }
            current = &mut next.next;
        }
    }
}

fn getch() -> char {
    let mut settings = termios::Termios::new(std::io::stdin().as_raw_fd()).unwrap();
    termios::cfsetispeed(&mut settings, termios::B115200).unwrap();
    termios::cfsetospeed(&mut settings, termios::B115200).unwrap();
    settings.c_lflag &= !(termios::ICANON | termios::ECHO);
    termios::tcsetattr(std::io::stdin().as_raw_fd(), termios::TCSANOW, &settings).unwrap();

    let mut buf = [0; 1];
    std::io::stdin().read_exact(&mut buf).unwrap();
    let ch = buf[0] as char;

    termios::tcsetattr(std::io::stdin().as_raw_fd(), termios::TCSANOW, &termios::Termios::default()).unwrap();

    ch
}

fn print_command(c: &Command) -> i32 {
    let mut terminal_size = termios::winsize {
        ws_row: 0,
        ws_col: 0,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };
    unsafe {
        libc::ioctl(2, libc::TIOCGWINSZ, &mut terminal_size);
    }

    let width = terminal_size.ws_col as usize;
    let mut lines = 0;

    if !c.name.is_empty() {
        eprint!("{}{}:{}{}\n", YELLOW, c.name, COLOR_OFF, WHITE);
        lines += 1;
    }

    let mut max_line_width = 0;
    let mut current = &c.children;
    while let Some(child) = current {
        let line_width = child.name.len();
        if line_width > max_line_width {
            max_line_width = line_width;
        }
        current = &child.next;
    }

    max_line_width += RIGHT_MARGIN;
    if max_line_width > width {
        max_line_width = width;
    }

    let items_per_row = width / (max_line_width + 5);

    current = &c.children;
    let mut current_item = 0;
    while let Some(child) = current {
        current_item += 1;

        if child.children.is_some() {
            eprint!(
                "{}{} {}➔{} {}+{:width$}{}\n",
                YELLOW,
                child.key,
                COLOR_OFF,
                PURPLE,
                COLOR_OFF,
                BLUE,
                max_line_width,
                child.name,
                COLOR_OFF
            );
        } else {
            eprint!(
                "{}{} {}➔{} {:width$}{COLOR_OFF}\n",
                YELLOW,
                child.key,
                COLOR_OFF,
                PURPLE,
                child.name,
                max_line_width
            );
        }

        if current_item % items_per_row == 0 {
            eprintln!("{}", COLOR_OFF);
            lines += 1;
        }

        current = &child.next;
    }

    eprintln!("{}", COLOR_OFF);
    lines += 1;

    lines as i32
}

fn clear_lines(count: i32) {
    for _ in 0..count {
        eprint!("\x1b[A\r\x1b[K");
    }
}

fn find_command(c: &Command, key: char) -> Option<&Command> {
    let mut current = &c.children;
    while let Some(child) = current {
        if child.key == key {
            return Some(child);
        }
        current = &child.next;
    }
    None
}

fn read_file(file: &str) -> String {
    let mut file = std::fs::File::open(file).expect("Failed to open file");
    let mut contents = Vec::new();
    file.read_to_end(&mut contents).expect("Failed to read file");
    String::from_utf8_lossy(&contents).into_owned()
}

fn command_run(c: &Command) -> i32 {
    if let Some(command) = c.command.strip_prefix("!") {
        if let Ok(output) = std::process::Command::new("sh")
            .args(&["-c", command])
            .output()
        {
            if output.status.success() {
                eprint!("{}", String::from_utf8_lossy(&output.stdout));
                1
            } else {
                eprint!("{}", String::from_utf8_lossy(&output.stderr));
                0
            }
        } else {
            0
        }
    } else {
        println!("{}", c.command);
        1
    }
}
```