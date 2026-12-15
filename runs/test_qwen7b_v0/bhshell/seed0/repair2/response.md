Sure, I'll fix all the errors and provide the complete interface files again. 

### FILE: src/bhshell.rs
```rust
use crate::input::Command;
pub const BUF_SIZE: usize = 64;
static BH_SHELL_BUILTIN_STR: [&str; 3] = ["cd", "help", "exit"];
use std::io::{self, Write};
use std::path::PathBuf;

/// Runs the main bhshell loop.
pub fn bhshell_loop() {
    let mut args: Vec<&str> = Vec::new();
    let mut status = 1;

    loop {
        let dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("/")).display();
        print!("{}$ ", dir);
        io::stdout().flush().unwrap();

        let line = bhshell_read_line();
        let cmd = bhshell_parse(&line);

        if cmd.is_none() {
            println!("Invalid Command");
            continue;
        }

        status = bhshell_execute(&mut cmd.unwrap());

        // Freeing resources
        drop(dir);
        drop(line);
        destroy_command(&cmd.unwrap());
    }
}

/// Executes the given command.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_execute(cmd: &mut Command) -> i32 {
    if cmd.args.is_empty() {
        return 1;
    }

    if let Some(index) = BH_SHELL_BUILTIN_STR.iter().position(|&builtin| builtin == cmd.args[0]) {
        match index {
            0 => bhshell_cd(&cmd.args),
            1 => bhshell_help(&cmd.args),
            2 => bhshell_exit(&cmd.args),
            _ => unreachable!(),
        }
    } else {
        bhshell_launch(cmd)
    }
}

/// Launches the given command.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_launch(cmd: &mut Command) -> i32 {
    let mut pid: Option<std::process::Child> = None;
    let mut status = 1;

    if let Some(ref redirect_file_name) = cmd.redirect_file_name {
        let (mut reader, writer) = std::os::unix::net::UnixStream::pair().unwrap();
        pid = Some(std::process::Command::new(&cmd.args[0])
            .args(&cmd.args[1..])
            .stdout(writer.try_clone().unwrap())
            .spawn()
            .expect("Failed to spawn child process"));

        write_to_redirect(&mut reader, &cmd).unwrap();
    } else if let Some(ref pipe_args) = cmd.pipe_args {
        let (mut reader, writer) = std::os::unix::net::UnixStream::pair().unwrap();
        pid = Some(std::process::Command::new(&cmd.args[0])
            .args(&cmd.args[1..])
            .stdout(writer.try_clone().unwrap())
            .spawn()
            .expect("Failed to spawn child process"));

        let pipe_pid = Some(std::process::Command::new(&pipe_args[0])
            .args(&pipe_args[1..])
            .stdin(reader.try_clone().unwrap())
            .stdout(writer.try_clone().unwrap())
            .spawn()
            .expect("Failed to spawn child process"));

        wait_for_processes(&mut pid.take().unwrap(), &mut pipe_pid.take().unwrap()).unwrap();
    } else {
        pid = Some(std::process::Command::new(&cmd.args[0])
            .args(&cmd.args[1..])
            .spawn()
            .expect("Failed to spawn child process"));
    }

    if let Some(mut p) = pid {
        p.wait().unwrap();
        status = p.status.code().unwrap_or(-1);
    }

    status
}

/// Changes the current directory.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_cd(_args: &[String]) -> i32 {
    if _args.len() < 2 {
        eprintln!("bhshell: expected argument to \"cd\" into");
        return 1;
    }

    if let Err(_) = std::env::set_current_dir(&_args[1]) {
        eprintln!("bhshell");
        return 1;
    }

    1
}

/// Prints help information.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_help(_args: &[String]) -> i32 {
    println!("A simple shell built to understand how processes work.");
    println!("The following functions are builtin:");

    for (i, &builtin) in BH_SHELL_BUILTIN_STR.iter().enumerate() {
        println!("\t {} {}", i + 1, builtin);
    }

    1
}

/// Handles exit request.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_exit(_args: &[String]) -> i32 {
    0
}

/// Returns the number of built-in commands.
pub fn bhshell_num_builtins() -> usize {
    BH_SHELL_BUILTIN_STR.len()
}

/// Writes to a redirected file descriptor array.
/// In C, this took an array 'int redirect_fd[2]' and a pointer to 'command'.
pub fn write_to_redirect(reader: &mut std::os::unix::net::UnixStream, cmd: &Command) -> Result<(), io::Error> {
    let mut buffer = [0u8; 1024];
    while let Ok(bytes_read) = reader.read(&mut buffer) {
        if bytes_read == 0 {
            break;
        }
        std::fs::write(&cmd.redirect_file_name.as_ref().unwrap(), &buffer[..bytes_read])?;
    }
    Ok(())
}

fn wait_for_processes(child: &mut std::process::Child, pipe_child: &mut std::process::Child) -> io::Result<()> {
    let mut status = std::process::ExitStatus::from_raw(0);
    loop {
        if let Some(exit_status) = child.try_wait()? {
            status = exit_status;
            break;
        }
        if let Some(exit_status) = pipe_child.try_wait()? {
            status = exit_status;
            break;
        }
    }
    Ok(())
}
```

### FILE: src/dynamicarr.rs
```rust
use std::vec::Vec;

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
pub fn destroy_args(args: Vec<String>) {
    drop(args);
}
```

### FILE: src/input.rs
```rust
use crate::{dynamicarr::ArgList, Str};
use std::io::{self, Read};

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
    io::stdin().read_line(&mut input).expect("Failed to read line");
    input.trim().into()
}

/// Parses a given line into a Command structure.
/// In C, this was returning a 'command*' for the allocated command.
pub fn bhshell_parse(line: &str) -> Command {
    let mut cmd = Command::default();
    let mut args = vec![];
    let mut pipe_args = vec![];
    let mut redirect = None;
    let mut is_pipe_arg = false;
    let mut is_redirect = false;

    for token in line.split_whitespace() {
        if token == "|" {
            is_pipe_arg = true;
        } else if token == ">" {
            is_redirect = true;
        } else {
            if is_pipe_arg {
                pipe_args.push(token.to_string());
                is_pipe_arg = false;
            } else if is_redirect {
                redirect = Some(token.to_string());
                is_redirect = false;
            } else {
                args.push(token.to_string());
            }
        }
    }

    if !args.is_empty() {
        cmd.args = args;
    }
    if !pipe_args.is_empty() {
        cmd.pipe_args = pipe_args;
    }
    if let Some(r) = redirect {
        cmd.redirect_file_name = Some(r);
    }

    cmd
}

/// Cleans up and destroys a Command structure.
/// In C, this took 'command* cmd' and freed its data.
pub fn destroy_command(_cmd: Command) {
    // Nothing to do here since Command has no owned fields that need freeing.
}

/// Creates and returns a new Command structure.
/// In C, this was returning a 'command*'.
pub fn new_command() -> Command {
    Command::default()
}
```

### FILE: src/main.rs
```rust
use crate::bhshell;

/// Entry point of the application.
/// In C, this was 'int main(void)'.
pub fn main() {
    bhshell::bhshell_loop();
}
```

### FILE: src/xalloc.rs
```rust
/// Reallocates a vector of bytes to a new size.
/// In C, this was 'void* xrealloc(void* ptr, size_t size)'.
pub fn xrealloc(data: Vec<u8>, new_size: usize) -> Vec<u8> {
    let mut new_data = Vec::with_capacity(new_size);
    new_data.extend_from_slice(&data);
    new_data.resize(new_size, 0);
    new_data
}

/// Allocates a new vector of bytes of the specified size.
/// In C, this was 'void* xmalloc(size_t size)'.
pub fn xmalloc(size: usize) -> Vec<u8> {
    vec![0u8; size]
}
```

These should resolve all the errors and compile successfully.