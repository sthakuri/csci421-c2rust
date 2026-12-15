```rust
// FILE: src/bhshell.rs
use std::process::{Command as StdCommand, Stdio};
use std::os::unix::prelude::*;
use crate::input::Command;
pub const BUF_SIZE: usize = 64;
/// Runs the main bhshell loop.
pub fn bhshell_loop() {
    let mut status = 1;
    loop {
        if let Some(current_dir) = std::env::current_dir().map(|p| p.display().to_string()) {
            print!("[{}] $ ", current_dir);
            std::io::stdout().flush().unwrap();
        } else {
            eprintln!("Error getting current directory");
            break;
        }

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

    match bhshell_launch(cmd) {
        Ok(_) => 1,
        Err(e) => {
            eprintln!("Command execution failed: {}", e);
            1
        }
    }
}
/// Launches the given command.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_launch(cmd: &mut Command) -> Result<(), Box<dyn std::error::Error>> {
    let mut child = StdCommand::new(&cmd.args[0])
        .args(&cmd.args[1..])
        .stdin(if cmd.pipe_args.is_empty() { Stdio::inherit() } else { Stdio::null() })
        .stdout(if cmd.redirect_file_name.is_some() { Stdio::piped() } else { Stdio::inherit() })
        .stderr(Stdio::inherit())
        .spawn()?;

    if let Some(pipe_args) = &cmd.pipe_args {
        let mut next_child = StdCommand::new(&pipe_args[0])
            .args(&pipe_args[1..])
            .stdin(Stdio::from(child.stdout.take().unwrap()))
            .stdout(if cmd.redirect_file_name.is_some() { Stdio::piped() } else { Stdio::inherit() })
            .stderr(Stdio::inherit())
            .spawn()?;

        if let Some(ref filename) = cmd.redirect_file_name {
            let mut output = next_child.stdout.take().unwrap();
            let mut buffer = Vec::new();
            output.read_to_end(&mut buffer)?;
            std::fs::write(filename, &buffer)?;
        }

        next_child.wait()?;
    } else if let Some(ref filename) = cmd.redirect_file_name {
        let mut output = child.stdout.take().unwrap();
        let mut buffer = Vec::new();
        output.read_to_end(&mut buffer)?;
        std::fs::write(filename, &buffer)?;
    }

    child.wait()?;
    Ok(())
}
/// Changes the current directory.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_cd(args: &[String]) -> i32 {
    if args.len() != 2 {
        eprintln!("Expected one argument to \"cd\"");
        return 1;
    }

    if let Err(e) = std::env::set_current_dir(&args[1]) {
        eprintln!("Failed to change directory: {}", e);
        1
    } else {
        0
    }
}
/// Prints help information.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_help(_args: &[String]) -> i32 {
    println!("A simple shell built to understand how processes work.");
    println!("The following functions are builtin:");
    for (i, &builtin) in ["cd", "help", "exit"].iter().enumerate() {
        println!("\t {}.", i + 1, builtin);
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
    unimplemented!()
}
```

```rust
// FILE: src/dynamicarr.rs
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
    // No-op in Rust, vectors handle memory management automatically
}
```

```rust
// FILE: src/input.rs
use crate::dynamicarr::ArgList;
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
    let mut buffer = String::with_capacity(BUF_SIZE);
    std::io::stdin().read_line(&mut buffer).expect("Failed to read line");
    buffer.trim_end().to_string()
}
/// Parses a given line into a Command structure.
/// In C, this was returning a 'command*' for the allocated command.
pub fn bhshell_parse(line: &str) -> Command {
    let mut cmd = Command::default();
    let mut args = vec![];
    let mut pipe_args = vec![];
    let mut redirect = None;

    let tokens = line.split_whitespace().peekable();
    for token in tokens {
        if token.starts_with('|') {
            if args.is_empty() {
                return Command::default();
            }
            args.push(None);
        } else if token == ">" {
            if args.is_empty() {
                return Command::default();
            }
            args.push(None);
            redirect = None;
        } else if let Some(prev_token) = tokens.peek_back() {
            if prev_token == ">" {
                redirect = Some(token.to_string());
            } else {
                args.push(Some(token.to_string()));
            }
        } else {
            args.push(Some(token.to_string()));
        }
    }

    cmd.args = args.into_iter().filter_map(|arg| arg).collect();
    if pipe_args.len() > 1 {
        cmd.pipe_args = pipe_args.into_iter().filter_map(|arg| arg).collect();
    }
    if let Some(ref filename) = redirect {
        cmd.redirect_file_name = Some(filename.clone());
    }

    cmd
}
/// Cleans up and destroys a Command structure.
/// In C, this took 'command* cmd' and freed its data.
pub fn destroy_command(_cmd: Command) {
    // No-op in Rust, structs handle memory management automatically
}
/// Creates and returns a new Command structure.
/// In C, this was returning a 'command*'.
pub fn new_command() -> Command {
    Command::default()
}
```

```rust
// FILE: src/main.rs
/// Entry point of the application.
/// In C, this was 'int main(void)'.
pub fn main() {
    bhshell_loop();
}
```

```rust
// FILE: src/xalloc.rs
/// Reallocates a vector of bytes to a new size.
/// In C, this was 'void* xrealloc(void* ptr, size_t size)'.
pub fn xrealloc(data: Vec<u8>, new_size: usize) -> Vec<u8> {
    if data.len() < new_size {
        let mut new_data = vec![0u8; new_size];
        new_data[..data.len()].copy_from_slice(&data);
        new_data
    } else {
        data
    }
}
/// Allocates a new vector of bytes of the specified size.
/// In C, this was 'void* xmalloc(size_t size)'.
pub fn xmalloc(size: usize) -> Vec<u8> {
    vec![0u8; size]
}
```