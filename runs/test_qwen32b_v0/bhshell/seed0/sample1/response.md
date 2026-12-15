### FILE: src/bhshell.rs
```rust
use crate::input::{Command, new_command, destroy_command};
use std::process::{Command as ProcessCommand, Stdio};
use std::fs::File;
use std::io::{self, Write};

pub const BUF_SIZE: usize = 64;

/// Runs the main bhshell loop.
pub fn bhshell_loop() {
    let mut status = 1;
    while status != 0 {
        let current_dir = std::env::current_dir().expect("Failed to get current directory");
        print!("[{}] $ ", current_dir.display());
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

    let builtins = ["cd", "help", "exit"];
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
    let mut child = if let Some(pipe_cmd) = &cmd.pipe_args {
        let mut left_cmd = ProcessCommand::new(&cmd.args[0]);
        left_cmd.args(&cmd.args[1..]).stdout(Stdio::piped());

        let mut right_cmd = ProcessCommand::new(&pipe_cmd[0]);
        right_cmd.args(&pipe_cmd[1..]).stdin(left_cmd.stdout.unwrap());

        right_cmd.spawn().expect("Failed to execute command")
    } else {
        let mut cmd = ProcessCommand::new(&cmd.args[0]);
        cmd.args(&cmd.args[1..]);

        if let Some(file) = &cmd.redirect_file_name {
            let file = File::create(file).expect("Failed to create file for redirection");
            cmd.stdout(file);
        }

        cmd.spawn().expect("Failed to execute command")
    };

    if let Some(file) = &cmd.redirect_file_name {
        write_to_redirect(&mut child, file);
    }

    let status = child.wait().expect("Failed to wait on command").success();
    if status {
        1
    } else {
        0
    }
}

/// Changes the current directory.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_cd(args: &[String]) -> i32 {
    if args.len() < 2 {
        eprintln!("bhshell: expected argument to \"cd\" into");
    } else {
        match std::env::set_current_dir(&args[1]) {
            Ok(_) => {}
            Err(e) => eprintln!("bhshell: {}", e),
        }
    }
    1
}

/// Prints help information.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_help(_args: &[String]) -> i32 {
    println!("A simple shell built to understand how processes work.");
    println!("The following functions are builtin:");

    let builtins = ["cd", "help", "exit"];
    for (i, builtin) in builtins.iter().enumerate() {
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
pub fn write_to_redirect(child: &mut std::process::Child, file: &str) {
    let output = child.stdout.take().unwrap();
    let mut file = File::create(file).expect("Could not open file");
    std::io::copy(&mut output.lock(), &mut file).expect("Could not write to file");
}
```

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
    // No need to do anything as Rust handles memory management.
}
```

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
    let mut line = String::new();
    io::stdin().read_line(&mut line).expect("Failed to read line");
    line.trim_end().to_string()
}

/// Parses a given line into a Command structure.
/// In C, this was returning a 'command*' for the allocated command.
pub fn bhshell_parse(line: &str) -> Command {
    let mut cmd = Command::default();
    let mut args = vec![];
    let mut pipe_args = vec![];
    let mut redirect = None;
    let mut current_arg = String::new();
    let mut current_state = "ARG";

    for ch in line.chars() {
        if ch == ' ' || ch == '\t' {
            if !current_arg.is_empty() {
                match current_state {
                    "ARG" => args.push(current_arg.clone()),
                    "PIPE_ARG" => pipe_args.push(current_arg.clone()),
                    "REDIRECT" => redirect = Some(current_arg.clone()),
                    _ => {}
                }
                current_arg.clear();
            }
        } else if ch == '|' {
            if !current_arg.is_empty() {
                args.push(current_arg.clone());
                current_arg.clear();
            }
            current_state = "PIPE_ARG";
        } else if ch == '>' {
            if !current_arg.is_empty() {
                match current_state {
                    "ARG" => args.push(current_arg.clone()),
                    "PIPE_ARG" => pipe_args.push(current_arg.clone()),
                    _ => {}
                }
                current_arg.clear();
            }
            current_state = "REDIRECT";
        } else {
            current_arg.push(ch);
        }
    }

    if !current_arg.is_empty() {
        match current_state {
            "ARG" => args.push(current_arg),
            "PIPE_ARG" => pipe_args.push(current_arg),
            "REDIRECT" => redirect = Some(current_arg),
            _ => {}
        }
    }

    cmd.args = args;
    cmd.pipe_args = pipe_args;
    cmd.redirect_file_name = redirect;
    cmd
}

/// Cleans up and destroys a Command structure.
/// In C, this took 'command* cmd' and freed its data.
pub fn destroy_command(_cmd: Command) {
    // No need to do anything as Rust handles memory management.
}

/// Creates and returns a new Command structure.
/// In C, this was returning a 'command*'.
pub fn new_command() -> Command {
    Command::default()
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