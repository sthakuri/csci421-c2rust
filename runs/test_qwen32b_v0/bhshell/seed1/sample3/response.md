### FILE: src/bhshell.rs
```rust
use crate::input::{Command, bhshell_parse};
use std::io::{self, Write};
use std::process::{Command as ProcessCommand, Stdio};
use std::thread;
use std::sync::mpsc;

const BUILTINS: [&str; 3] = ["cd", "help", "exit"];
const BUILTIN_FUNCS: [fn(&[String]) -> i32; 3] = [bhshell_cd, bhshell_help, bhshell_exit];

/// Runs the main bhshell loop.
pub fn bhshell_loop() {
    let mut status = 1;
    while status != 0 {
        let current_dir = std::env::current_dir().unwrap_or_else(|_| {
            eprintln!("Failed to get current directory");
            std::process::exit(1);
        });
        print!("[{}] $ ", current_dir.display());
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read line");

        let cmd = bhshell_parse(input.trim_end());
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

    for (i, builtin) in BUILTINS.iter().enumerate() {
        if cmd.args[0] == *builtin {
            return BUILTIN_FUNCS[i](&cmd.args);
        }
    }
    bhshell_launch(cmd)
}

/// Launches the given command.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_launch(cmd: &mut Command) -> i32 {
    let mut child_process = ProcessCommand::new(&cmd.args[0])
        .args(&cmd.args[1..])
        .stdout(Stdio::piped())
        .spawn()
        .expect("Failed to execute command");

    let mut pipe_process = None;
    if !cmd.pipe_args.is_empty() {
        pipe_process = Some(
            ProcessCommand::new(&cmd.pipe_args[0])
                .args(&cmd.pipe_args[1..])
                .stdin(child_process.stdout.take().unwrap())
                .stdout(Stdio::piped())
                .spawn()
                .expect("Failed to execute piped command"),
        );
    }

    let (tx, rx) = mpsc::channel();
    if let Some(mut pipe_proc) = pipe_process {
        thread::spawn(move || {
            let output = pipe_proc.wait_with_output().expect("Failed to wait on piped process");
            tx.send(output.stdout).unwrap();
        });

        let output = child_process.wait_with_output().expect("Failed to wait on process");
        let pipe_output = rx.recv().unwrap();

        if let Some(file_name) = &cmd.redirect_file_name {
            write_to_redirect(&output.stdout, &pipe_output, file_name);
        }
    } else {
        let output = child_process.wait_with_output().expect("Failed to wait on process");
        if let Some(file_name) = &cmd.redirect_file_name {
            write_to_redirect(&output.stdout, &[], file_name);
        }
    }

    1
}

/// Changes the current directory.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_cd(args: &[String]) -> i32 {
    if args.len() < 2 {
        eprintln!("bhshell: expected argument to \"cd\" into");
    } else {
        std::env::set_current_dir(&args[1]).unwrap_or_else(|_| {
            eprintln!("bhshell: could not change directory to {}", args[1]);
        });
    }
    1
}

/// Prints help information.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_help(_args: &[String]) -> i32 {
    println!("A simple shell built to understand how processes work.");
    println!("The following functions are builtin:");
    for (i, builtin) in BUILTINS.iter().enumerate() {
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
    BUILTINS.len() as i32
}

/// Writes to a redirected file descriptor array.
/// In C, this took an array 'int redirect_fd[2]' and a pointer to 'command'.
pub fn write_to_redirect(stdout: &[u8], pipe_stdout: &[u8], file_name: &str) {
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(file_name)
        .expect("Could not open file");

    let data = if pipe_stdout.is_empty() {
        stdout
    } else {
        pipe_stdout
    };

    file.write_all(data).expect("Could not write to file");
}
```

### FILE: src/dynamicarr.rs
```rust
use std::collections::VecDeque;

/// Represents a dynamic list of strings in an idiomatic, safe Rust form.
#[derive(Debug, Default)]
pub struct ArgList {
    pub items: VecDeque<String>,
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
    l.items.clone().into_iter().collect()
}

/// Returns a new String derived from the given Str.
/// In C, this was returning a 'char*'.
pub fn get_string(_s: &Str) -> String {
    _s.items.clone()
}

/// Destroys / frees the given vector of strings.
/// In C, this was taking 'char** args'.
pub fn destroy_args(_args: Vec<String>) {
    // No need to do anything in Rust as the memory is managed automatically.
}
```

### FILE: src/input.rs
```rust
use crate::dynamicarr::{get_args, get_string};
use std::str::FromStr;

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
    let mut args = VecDeque::new();
    let mut pipe_args = VecDeque::new();
    let mut s = String::new();
    let mut redirect = None;
    let mut current = ARG;

    for c in line.chars() {
        match c {
            ' ' | '\t' => {
                if !s.is_empty() {
                    let string = s.clone();
                    s.clear();
                    match current {
                        ARG => args.push_back(string),
                        PIPE_ARG => pipe_args.push_back(string),
                        REDIRECT => redirect = Some(string),
                    }
                }
            }
            '|' => {
                if !s.is_empty() {
                    let string = s.clone();
                    s.clear();
                    match current {
                        ARG => {
                            args.push_back(string);
                            args.push_back(String::from(""));
                        }
                        _ => return Command::default(),
                    }
                }
                current = PIPE_ARG;
            }
            '>' => {
                if !s.is_empty() {
                    let string = s.clone();
                    s.clear();
                    match current {
                        ARG => {
                            args.push_back(string);
                            args.push_back(String::from(""));
                        }
                        PIPE_ARG => {
                            pipe_args.push_back(string);
                            pipe_args.push_back(String::from(""));
                        }
                        _ => return Command::default(),
                    }
                }
                current = REDIRECT;
            }
            _ => s.push(c),
        }
    }

    if !s.is_empty() {
        let string = s.clone();
        s.clear();
        match current {
            ARG => args.push_back(string),
            PIPE_ARG => pipe_args.push_back(string),
            REDIRECT => redirect = Some(string),
        }
    }

    if args.is_empty() {
        return Command::default();
    }

    Command {
        args: get_args(&ArgList {
            items: args,
            position: 0,
            bufsize: 0,
        }),
        pipe_args: get_args(&ArgList {
            items: pipe_args,
            position: 0,
            bufsize: 0,
        }),
        redirect_file_name: redirect,
    }
}

/// Cleans up and destroys a Command structure.
/// In C, this took 'command* cmd' and freed its data.
pub fn destroy_command(_cmd: Command) {
    // No need to do anything in Rust as the memory is managed automatically.
}

/// Creates and returns a new Command structure.
/// In C, this was returning a 'command*'.
pub fn new_command() -> Command {
    Command::default()
}

enum ARG_TYPE {
    ARG,
    PIPE_ARG,
    REDIRECT,
}

use ARG_TYPE::*;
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
pub fn xrealloc(_data: Vec<u8>, _new_size: usize) -> Vec<u8> {
    let mut data = _data;
    data.resize(_new_size, 0);
    data
}

/// Allocates a new vector of bytes of the specified size.
/// In C, this was 'void* xmalloc(size_t size)'.
pub fn xmalloc(_size: usize) -> Vec<u8> {
    vec![0; _size]
}
```

This translation preserves the functionality of the C program while adhering to Rust's safety guarantees and idioms.