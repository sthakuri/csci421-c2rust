Let's translate the C code into safe, idiomatic Rust. We'll start by implementing the `xalloc.rs` file, followed by `dynamicarr.rs`, `input.rs`, `bhshell.rs`, and finally `main.rs`.

### FILE: src/xalloc.rs
```rust
/// Allocates a new vector of bytes of the specified size.
/// In C, this was 'void* xmalloc(size_t size)'.
pub fn xmalloc(size: usize) -> Vec<u8> {
    vec![0u8; size]
}

/// Reallocates a vector of bytes to a new size.
/// In C, this was 'void* xrealloc(void* ptr, size_t size)'.
pub fn xrealloc(mut data: Vec<u8>, new_size: usize) -> Vec<u8> {
    if new_size <= data.len() {
        data.truncate(new_size);
    } else {
        let additional = new_size - data.len();
        data.extend(std::iter::repeat(0u8).take(additional));
    }
    data
}
```

### FILE: src/dynamicarr.rs
```rust
use crate::xalloc;

pub const DA_BUFFER_SIZE: usize = 16;

/// Represents a dynamic list of strings in an idiomatic, safe Rust form.
#[derive(Debug, Default)]
pub struct ArgList {
    pub items: Vec<String>,
    pub position: usize,
    pub bufsize: usize,
}

/// Represents a dynamic string in an idiomatic, safe Rust form.
#[derive(Debug, Default)]
pub struct Str {
    pub items: String,
    pub position: usize,
    pub bufsize: usize,
}

/// Returns a new vector of strings derived from the given ArgList.
/// In C, this was returning a 'char**'.
pub fn get_args(l: &ArgList) -> Vec<String> {
    if l.position == 0 {
        return Vec::new();
    }
    l.items.clone()
}

/// Returns a new String derived from the given Str.
/// In C, this was returning a 'char*'.
pub fn get_string(s: &Str) -> String {
    s.items.clone()
}

/// Destroys / frees the given vector of strings.
/// In C, this was taking 'char** args'.
pub fn destroy_args(_args: Vec<String>) {
    // In Rust, dropping the vector will free its contents.
}
```

### FILE: src/input.rs
```rust
use crate::dynamicarr::{get_args, ArgList, Str};

/// Represents a command, including its arguments, pipe-arguments,
/// and redirection information, in a safe Rust form.
#[derive(Debug, Default)]
pub struct Command {
    pub args: Vec<String>,
    pub pipe_args: Vec<String>,
    pub redirect_file_name: Option<String>,
}

/// Reads a line of input from the user.
/// In C, this was returning a 'char*'.
pub fn bhshell_read_line() -> String {
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).expect("Failed to read line");
    input.trim_end().to_string()
}

/// Parses a given line into a Command structure.
/// In C, this was returning a 'command*' for the allocated command.
pub fn bhshell_parse(line: &str) -> Command {
    let mut args = ArgList::default();
    let mut pipe_args = ArgList::default();
    let mut s = Str::default();
    let mut redirect: Option<String> = None;
    let mut current = "ARG";

    for c in line.chars() {
        if c.is_whitespace() {
            if s.position > 0 {
                let string = get_string(&s);
                match current {
                    "ARG" => args.items.push(string),
                    "PIPE_ARG" => pipe_args.items.push(string),
                    _ => redirect = Some(string),
                }
                s.items.clear();
                s.position = 0;
            }
        } else if c == '|' {
            if s.position > 0 {
                let string = get_string(&s);
                match current {
                    "ARG" => args.items.push(string),
                    _ => return Command::default(),
                }
                args.items.push(String::new());
                s.items.clear();
                s.position = 0;
            }
            current = "PIPE_ARG";
        } else if c == '>' {
            if s.position > 0 {
                let string = get_string(&s);
                match current {
                    "ARG" => args.items.push(string),
                    "PIPE_ARG" => pipe_args.items.push(string),
                    _ => return Command::default(),
                }
                s.items.clear();
                s.position = 0;
            }
            current = "REDIRECT";
        } else {
            s.items.push(c);
            s.position += 1;
        }
    }

    if s.position > 0 {
        let string = get_string(&s);
        match current {
            "ARG" => args.items.push(string),
            "PIPE_ARG" => pipe_args.items.push(string),
            _ => redirect = Some(string),
        }
    }

    if args.items.is_empty() {
        return Command::default();
    }

    let mut cmd = Command::default();
    cmd.args = args.items;
    if !pipe_args.items.is_empty() {
        cmd.pipe_args = pipe_args.items;
    }
    cmd.redirect_file_name = redirect;

    cmd
}

/// Cleans up and destroys a Command structure.
/// In C, this took 'command* cmd' and freed its data.
pub fn destroy_command(_cmd: Command) {
    // In Rust, dropping the command will free its contents.
}

/// Creates and returns a new Command structure.
/// In C, this was returning a 'command*'.
pub fn new_command() -> Command {
    Command::default()
}
```

### FILE: src/bhshell.rs
```rust
use crate::input::{bhshell_parse, bhshell_read_line, Command};
use std::process::{self, Command as ProcessCommand, Stdio};
use std::fs::File;
use std::io::{self, Write};

pub const BUF_SIZE: usize = 64;

/// Runs the main bhshell loop.
pub fn bhshell_loop() {
    let mut status = 1;
    loop {
        let dir = std::env::current_dir().expect("Failed to get current directory");
        print!("[{}] $ ", dir.display());
        io::stdout().flush().unwrap();

        let line = bhshell_read_line();
        let mut cmd = bhshell_parse(&line);
        if cmd.args.is_empty() {
            println!("Invalid Command");
            continue;
        }

        status = bhshell_execute(&mut cmd);
    }
}

/// Executes the given command.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_execute(cmd: &mut Command) -> i32 {
    if cmd.args.is_empty() {
        return 1;
    }

    let builtins = ["cd", "help", "exit"];
    let builtin_funcs = [bhshell_cd, bhshell_help, bhshell_exit];

    for (i, &builtin) in builtins.iter().enumerate() {
        if cmd.args[0] == builtin {
            return builtin_funcs[i](&cmd.args);
        }
    }
    bhshell_launch(cmd)
}

/// Launches the given command.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_launch(cmd: &mut Command) -> i32 {
    let mut child = ProcessCommand::new(&cmd.args[0])
        .args(&cmd.args[1..]);

    if let Some(ref pipe_args) = cmd.pipe_args {
        let mut pipe_child = ProcessCommand::new(&pipe_args[0])
            .args(&pipe_args[1..])
            .stdin(Stdio::piped())
            .spawn()
            .expect("Failed to spawn pipe child process");

        let pipe_stdin = pipe_child.stdin.take().unwrap();
        child.stdout(Stdio::from(pipe_stdin));
        let pipe_status = pipe_child.wait().expect("Failed to wait on pipe child process");

        if !pipe_status.success() {
            eprintln!("Pipe command failed with status: {}", pipe_status);
            return 1;
        }
    }

    let mut child = child.spawn().expect("Failed to spawn child process");

    if let Some(ref redirect_file_name) = cmd.redirect_file_name {
        let file = File::create(redirect_file_name).expect("Failed to create redirect file");
        child.stdout(Stdio::from(file));
    }

    let status = child.wait().expect("Failed to wait on child process");

    if !status.success() {
        eprintln!("Command failed with status: {}", status);
        return 1;
    }

    1
}

/// Changes the current directory.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_cd(args: &[String]) -> i32 {
    if args.len() < 2 {
        eprintln!("bhshell: expected argument to \"cd\" into");
        return 1;
    }
    if let Err(e) = std::env::set_current_dir(&args[1]) {
        eprintln!("bhshell: {}", e);
    }
    1
}

/// Prints help information.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_help(_args: &[String]) -> i32 {
    println!("A simple shell built to understand how processes work.");
    println!("The following functions are builtin:");
    for (i, &builtin) in ["cd", "help", "exit"].iter().enumerate() {
        println!("\t{}. {}", i + 1, builtin);
    }
    1
}

/// Handles exit request.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_exit(_args: &[String]) -> i32 {
    process::exit(0);
}

/// Returns the number of built-in commands.
pub fn bhshell_num_builtins() -> i32 {
    3
}

/// Writes to a redirected file descriptor array.
/// In C, this took an array 'int redirect_fd[2]' and a pointer to 'command'.
pub fn write_to_redirect(_redirect_fd: &mut [i32; 2], _cmd: &mut Command) {
    // This function is no longer needed in Rust due to the use of File and Pipe APIs.
}
```

### FILE: src/main.rs
```rust
/// Entry point of the application.
/// In C, this was 'int main(void)'.
fn main() {
    crate::bhshell::bhshell_loop();
}
```

This translation ensures that the Rust version of the bhshell mimics the behavior of the original C code while adhering to safe Rust practices.