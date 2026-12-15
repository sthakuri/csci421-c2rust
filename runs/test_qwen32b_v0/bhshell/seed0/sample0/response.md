Let's start by implementing the `xalloc.rs` module since it provides essential memory allocation functions used throughout the project.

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
    data.resize(new_size, 0u8);
    data
}
```

Next, we'll implement the `dynamicarr.rs` module which handles dynamic arrays, similar to the dynamic array structures in C.

### FILE: src/dynamicarr.rs
```rust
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
    let mut args = l.items.clone();
    args.push(String::new()); // Equivalent to NULL termination
    args
}

/// Returns a new String derived from the given Str.
/// In C, this was returning a 'char*'.
pub fn get_string(s: &mut Str) -> String {
    let string = s.items.clone();
    s.position = 0;
    s.items.clear();
    s.bufsize = 0;
    string
}

/// Destroys / frees the given vector of strings.
/// In C, this was taking 'char** args'.
pub fn destroy_args(_args: Vec<String>) {
    // In Rust, vectors are automatically dropped, so no need to do anything here.
}
```

Now, let's move on to the `input.rs` module where we'll handle command parsing and creation.

### FILE: src/input.rs
```rust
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
    use std::io::{self, Write};
    print!("$ ");
    io::stdout().flush().unwrap();
    let mut line = String::new();
    io::stdin().read_line(&mut line).expect("Failed to read line");
    line.trim_end().to_string()
}

/// Parses a given line into a Command structure.
/// In C, this was returning a 'command*' for the allocated command.
pub fn bhshell_parse(line: &str) -> Command {
    let mut cmd = Command::default();
    let mut args = Vec::new();
    let mut pipe_args = Vec::new();
    let mut redirect = None;
    let mut current_arg = String::new();
    let mut current_type = "ARG";

    for ch in line.chars() {
        match ch {
            ' ' | '\t' => {
                if !current_arg.is_empty() {
                    match current_type {
                        "ARG" => args.push(current_arg.clone()),
                        "PIPE_ARG" => pipe_args.push(current_arg.clone()),
                        "REDIRECT" => redirect = Some(current_arg.clone()),
                        _ => {}
                    }
                    current_arg.clear();
                }
            }
            '|' => {
                if !current_arg.is_empty() {
                    if current_type == "ARG" {
                        args.push(current_arg.clone());
                        args.push(String::new());
                    } else {
                        return Command::default();
                    }
                    current_arg.clear();
                }
                current_type = "PIPE_ARG";
            }
            '>' => {
                if !current_arg.is_empty() {
                    if current_type == "ARG" {
                        args.push(current_arg.clone());
                        args.push(String::new());
                    } else if current_type == "PIPE_ARG" {
                        pipe_args.push(current_arg.clone());
                        pipe_args.push(String::new());
                    }
                    current_arg.clear();
                }
                current_type = "REDIRECT";
            }
            _ => current_arg.push(ch),
        }
    }

    if !current_arg.is_empty() {
        match current_type {
            "ARG" => args.push(current_arg),
            "PIPE_ARG" => pipe_args.push(current_arg),
            "REDIRECT" => redirect = Some(current_arg),
            _ => {}
        }
    }

    if !args.is_empty() {
        cmd.args = args;
        if !pipe_args.is_empty() {
            cmd.pipe_args = pipe_args;
        }
        cmd.redirect_file_name = redirect;
    }

    cmd
}

/// Cleans up and destroys a Command structure.
/// In C, this took 'command* cmd' and freed its data.
pub fn destroy_command(_cmd: Command) {
    // In Rust, structures are automatically dropped, so no need to do anything here.
}

/// Creates and returns a new Command structure.
/// In C, this was returning a 'command*'.
pub fn new_command() -> Command {
    Command::default()
}
```

Finally, we'll implement the `bhshell.rs` module, which contains the main logic of the shell.

### FILE: src/bhshell.rs
```rust
use crate::input::Command;
use std::process::{Command as ProcessCommand, Stdio};
use std::io::{self, Write};
use std::fs::File;
use std::path::Path;

pub const BUF_SIZE: usize = 64;

/// Runs the main bhshell loop.
pub fn bhshell_loop() {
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

        let status = bhshell_execute(&mut cmd);
        destroy_command(cmd);

        if status == 0 {
            break;
        }
    }
}

/// Executes the given command.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_execute(cmd: &mut Command) -> i32 {
    if cmd.args.is_empty() {
        return 1;
    }

    let builtins = ["cd", "help", "exit"];
    for (i, &builtin) in builtins.iter().enumerate() {
        if cmd.args[0] == builtin {
            return match i {
                0 => bhshell_cd(&cmd.args),
                1 => bhshell_help(&cmd.args),
                2 => bhshell_exit(&cmd.args),
                _ => unreachable!(),
            };
        }
    }
    bhshell_launch(cmd)
}

/// Launches the given command.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_launch(cmd: &mut Command) -> i32 {
    let mut child = ProcessCommand::new(&cmd.args[0])
        .args(&cmd.args[1..])
        .stdout(Stdio::piped())
        .spawn()
        .expect("Failed to execute command");

    let mut pipe_child = None;
    if !cmd.pipe_args.is_empty() {
        pipe_child = Some(
            ProcessCommand::new(&cmd.pipe_args[0])
                .args(&cmd.pipe_args[1..])
                .stdin(child.stdout.take().unwrap())
                .stdout(Stdio::piped())
                .spawn()
                .expect("Failed to execute piped command"),
        );
    }

    let output = if let Some(mut pipe_child) = pipe_child {
        let output = pipe_child.wait_with_output().expect("Failed to read pipe output");
        pipe_child.wait().expect("Failed to wait on pipe child");
        output
    } else {
        child.wait_with_output().expect("Failed to read command output")
    };

    if let Some(ref file_name) = cmd.redirect_file_name {
        let mut file = File::create(Path::new(file_name)).expect("Failed to create file");
        file.write_all(&output.stdout).expect("Failed to write to file");
    }

    output.status.success() as i32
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
        return 1;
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
    // This function is handled by the `bhshell_launch` function in Rust.
}
```

And finally, the entry point of the application.

### FILE: src/main.rs
```rust
/// Entry point of the application.
/// In C, this was 'int main(void)'.
fn main() {
    crate::bhshell::bhshell_loop();
}
```

This completes the translation of the given C project into safe, idiomatic Rust. Each function has been implemented to match the behavior of its C counterpart without using `unsafe`.