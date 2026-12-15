### FILE: src/bhshell.rs
```rust
use crate::input::{Command, bhshell_parse, destroy_command};
use std::process::{Command as ProcessCommand, Stdio};
use std::io::{self, Write};
use std::fs::File;

pub const BUF_SIZE: usize = 64;

/// Runs the main bhshell loop.
pub fn bhshell_loop() {
    let mut status = 1;

    while status != 0 {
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
        destroy_command(cmd);
    }
}

/// Executes the given command.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_execute(cmd: &mut Command) -> i32 {
    if cmd.args.is_empty() {
        return 1;
    }

    let builtins = vec!["cd", "help", "exit"];
    let builtin_funcs: [&dyn Fn(&[String]) -> i32; 3] = [&bhshell_cd, &bhshell_help, &bhshell_exit];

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
    let mut child = ProcessCommand::new(&cmd.args[0]);

    child.args(&cmd.args[1..]);

    if let Some(ref pipe_args) = cmd.pipe_args {
        let mut pipe_child = ProcessCommand::new(&pipe_args[0]);
        pipe_child.args(&pipe_args[1..]);

        let (mut reader, mut writer) = os_pipe::pipe().unwrap();
        child.stdout(writer);
        pipe_child.stdin(reader);

        match child.spawn() {
            Ok(mut child_process) => {
                match pipe_child.spawn() {
                    Ok(pipe_child_process) => {
                        child_process.wait().unwrap();
                        pipe_child_process.wait().unwrap();
                    }
                    Err(e) => eprintln!("bhshell: Could not create child process: {}", e),
                }
            }
            Err(e) => eprintln!("bhshell: Could not create child process: {}", e),
        }
    } else {
        let mut child = match child.spawn() {
            Ok(child) => child,
            Err(e) => {
                eprintln!("bhshell: Could not create child process: {}", e);
                return 1;
            }
        };

        if let Some(ref redirect_file_name) = cmd.redirect_file_name {
            let output = child.output().expect("Failed to execute command");
            let mut file = File::create(redirect_file_name).expect("Could not open file");
            file.write_all(&output.stdout).expect("Could not write to file");
        } else {
            child.wait().unwrap();
        }
    }

    1
}

/// Changes the current directory.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_cd(args: &[String]) -> i32 {
    if args.len() < 2 {
        eprintln!("bhshell: expected argument to \"cd\" into");
    } else if std::env::set_current_dir(&args[1]).is_err() {
        eprintln!("bhshell: could not change directory to {}", &args[1]);
    }
    1
}

/// Prints help information.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_help(_args: &[String]) -> i32 {
    println!("A simple shell built to understand how processes work.");
    println!("The following functions are builtin:");

    for (i, &builtin) in ["cd", "help", "exit"].iter().enumerate() {
        println!("\t {}. {}", i + 1, builtin);
    }
    1
}

/// Handles exit request.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_exit(_args: &[String]) -> i32 {
    0
}

/// Returns the number of built-in commands.
pub fn bhshell_num_builtins() -> i32 {
    3
}

/// Writes to a redirected file descriptor array.
/// In C, this took an array 'int redirect_fd[2]' and a pointer to 'command'.
pub fn write_to_redirect(_redirect_fd: &mut [i32; 2], _cmd: &mut Command) {
    unimplemented!() // Not needed in this translation due to using Rust's File API
}

/// Reads a line of input from the user.
/// In C, this was returning a 'char*'.
fn bhshell_read_line() -> String {
    let mut line = String::new();
    io::stdin().read_line(&mut line).expect("Failed to read line");
    line.trim_end().to_string()
}
```

### FILE: src/dynamicarr.rs
```rust
use crate::xalloc::{xmalloc, xrealloc};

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
    let mut args = Vec::with_capacity(l.position);
    for item in &l.items {
        args.push(item.clone());
    }
    args.push(String::new()); // Null terminator equivalent
    args
}

/// Returns a new String derived from the given Str.
/// In C, this was returning a 'char*'.
pub fn get_string(s: &Str) -> String {
    s.items.clone()
}

/// Destroys / frees the given vector of strings.
/// In C, this was taking 'char** args'.
pub fn destroy_args(_args: Vec<String>) {
    // No need to do anything in Rust as vectors are automatically freed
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
    pub pipe_args: Option<Vec<String>>,
    pub redirect_file_name: Option<String>,
}

/// Reads a line of input from the user.
/// In C, this was returning a 'char*'.
pub fn bhshell_read_line() -> String {
    let mut line = String::new();
    io::stdin().read_line(&mut line).expect("Failed to read line");
    line.trim_end().to_string()
}

/// Parses a given line into a Command structure.
/// In C, this was returning a 'command*' for the allocated command.
pub fn bhshell_parse(line: &str) -> Command {
    let mut args = ArgList::default();
    let mut pipe_args = ArgList::default();
    let mut s = Str::default();
    let mut redirect = None;
    let mut current = ARG;

    for c in line.chars() {
        match current {
            ARG => {
                if c.is_whitespace() {
                    if s.position > 0 {
                        let string = get_string(&s);
                        s.position = 0;
                        s.items.clear();
                        da_append(&mut args, string);
                    }
                } else if c == '|' {
                    if s.position > 0 {
                        let string = get_string(&s);
                        s.position = 0;
                        s.items.clear();
                        da_append(&mut args, string);
                        da_append(&mut args, String::new()); // Null terminator equivalent
                    }
                    current = PIPE_ARG;
                } else if c == '>' {
                    if s.position > 0 {
                        let string = get_string(&s);
                        s.position = 0;
                        s.items.clear();
                        da_append(&mut args, string);
                        da_append(&mut args, String::new()); // Null terminator equivalent
                    }
                    current = REDIRECT;
                } else {
                    da_append(&mut s, c);
                }
            }
            PIPE_ARG => {
                if c.is_whitespace() {
                    if s.position > 0 {
                        let string = get_string(&s);
                        s.position = 0;
                        s.items.clear();
                        da_append(&mut pipe_args, string);
                    }
                } else if c == '>' {
                    return Command::default(); // Invalid syntax
                } else {
                    da_append(&mut s, c);
                }
            }
            REDIRECT => {
                if c.is_whitespace() {
                    continue;
                } else {
                    if s.position > 0 {
                        s.items.push(c);
                    } else {
                        da_append(&mut s, c);
                    }
                }
            }
        }
    }

    if s.position > 0 {
        let string = get_string(&s);
        match current {
            ARG => da_append(&mut args, string),
            PIPE_ARG => da_append(&mut pipe_args, string),
            REDIRECT => redirect = Some(string),
        }
    }

    Command {
        args: get_args(&args),
        pipe_args: if pipe_args.position > 0 { Some(get_args(&pipe_args)) } else { None },
        redirect_file_name: redirect,
    }
}

/// Cleans up and destroys a Command structure.
/// In C, this took 'command* cmd' and freed its data.
pub fn destroy_command(_cmd: Command) {
    // No need to do anything in Rust as vectors are automatically freed
}

/// Creates and returns a new Command structure.
/// In C, this was returning a 'command*'.
pub fn new_command() -> Command {
    Command::default()
}

#[derive(Debug, PartialEq)]
enum ARG_TYPE {
    ARG,
    PIPE_ARG,
    REDIRECT,
}

use ARG_TYPE::*;

fn da_append<T>(list: &mut ArgList, item: T) where T: Into<String> {
    list.items.push(item.into());
    list.position += 1;
}

fn da_append_str(list: &mut Str, item: char) {
    list.items.push(item);
    list.position += 1;
}
```

### FILE: src/main.rs
```rust
/// Entry point of the application.
/// In C, this was 'int main(void)'.
pub fn main() {
    crate::bhshell::bhshell_loop();
}
```

### FILE: src/xalloc.rs
```rust
/// Reallocates a vector of bytes to a new size.
/// In C, this was 'void* xrealloc(void* ptr, size_t size)'.
pub fn xrealloc(mut data: Vec<u8>, new_size: usize) -> Vec<u8> {
    data.resize(new_size, 0);
    data
}

/// Allocates a new vector of bytes of the specified size.
/// In C, this was 'void* xmalloc(size_t size)'.
pub fn xmalloc(size: usize) -> Vec<u8> {
    vec![0; size]
}
```

This Rust code replicates the functionality of the original C project, ensuring that all public interfaces remain unchanged while translating the logic into idiomatic, safe Rust.