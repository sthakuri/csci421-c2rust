### FILE: src/bhshell.rs

```rust
use std::env;
use std::ffi::CString;
use std::io::{self, Write};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;

use crate::input::Command;

const BH_SHELL_BUILTIN_STR: [&str; 3] = ["cd", "help", "exit"];
const BH_SHELL_BUILTIN_FUNC: [fn(&[String]) -> i32; 3] = [
    bhshell_cd,
    bhshell_help,
    bhshell_exit,
];

pub const BUF_SIZE: usize = 64;

/// Runs the main bhshell loop.
pub fn bhshell_loop() {
    let mut prev_dir = env::current_dir().expect("Failed to get current directory");
    loop {
        print!("[{}] $ ", prev_dir.display());
        io::stdout().flush().unwrap();
        match bhshell_read_line() {
            Some(line) => {
                let cmd = bhshell_parse(&line);
                if cmd.is_none() {
                    println!("Invalid Command");
                    continue;
                }
                let status = bhshell_execute(&mut cmd.unwrap());
                prev_dir = env::current_dir().expect("Failed to get current directory");
                if status == 0 {
                    break;
                }
            }
            None => break,
        }
    }
}

/// Executes the given command.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_execute(cmd: &mut Command) -> i32 {
    if cmd.args.is_empty() {
        return 1;
    }

    for &(builtin_str, builtin_func) in BH_SHELL_BUILTIN_STR.iter().zip(BH_SHELL_BUILTIN_FUNC.iter()) {
        if cmd.args[0] == builtin_str {
            return builtin_func(&cmd.args);
        }
    }
    bhshell_launch(cmd)
}

/// Launches the given command.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_launch(cmd: &mut Command) -> i32 {
    let mut command = CString::new(cmd.args.join(" ")).expect("Failed to create CString");

    let mut redirect_fd: [std::os::fd::RawFd; 2] = [-1, -1];
    if let Some(file_name) = cmd.redirect_file_name.as_ref() {
        let fd = open(file_name, libc::O_WRONLY | libc::O_CREAT | libc::O_TRUNC, 0o644);
        if fd == -1 {
            eprintln!("bhshell: Could not open file for writing");
            return 1;
        }
        redirect_fd[1] = fd;
    }

    let mut pipe_fd: [std::os::fd::RawFd; 2] = [-1, -1];
    if let Some(_) = cmd.pipe_args.as_ref() {
        if unsafe { libc::pipe(pipe_fd.as_mut_ptr()) } == -1 {
            eprintln!("bhshell: Could not create pipe");
            return 1;
        }
    }

    let pid = unsafe { libc::fork() };
    match pid {
        -1 => {
            eprintln!("bhshell: Could not create child process");
            return 1;
        }
        0 => {
            if let Some(_) = cmd.pipe_args.as_ref() {
                unsafe {
                    libc::close(pipe_fd[0]);
                    if libc::dup2(pipe_fd[1], libc::STDOUT_FILENO) == -1 {
                        eprintln!("bhshell: Could not redirect stdout");
                        libc::_exit(1);
                    }
                    libc::close(pipe_fd[1]);
                    if redirect_fd[1] != -1 {
                        libc::close(redirect_fd[0]);
                        libc::close(redirect_fd[1]);
                    }
                }
            }
            if let Some(_) = cmd.pipe_args.as_ref() && redirect_fd[1] != -1 {
                unsafe {
                    libc::close(redirect_fd[0]);
                    if libc::dup2(redirect_fd[1], libc::STDOUT_FILENO) == -1 {
                        eprintln!("bhshell: Could not redirect stdout to file");
                        libc::_exit(1);
                    }
                    libc::close(redirect_fd[1]);
                }
            }

            let status = unsafe { libc::execvp(command.as_ptr(), command.to_bytes_with_nul().as_ptr() as *const _) };
            if status == -1 {
                eprintln!("bhshell: Failed to execute command");
                libc::_exit(1);
            }
        }
        _ => {}
    }

    if let Some(_) = cmd.pipe_args.as_ref() {
        let pid_pipe = unsafe { libc::fork() };
        match pid_pipe {
            -1 => {
                eprintln!("bhshell: Could not create child process");
                return 1;
            }
            0 => {
                if redirect_fd[1] != -1 {
                    unsafe {
                        libc::close(redirect_fd[0]);
                        if libc::dup2(redirect_fd[1], libc::STDOUT_FILENO) == -1 {
                            eprintln!("bhshell: Could not redirect stdout to file");
                            libc::_exit(1);
                        }
                        libc::close(redirect_fd[1]);
                    }
                }

                unsafe {
                    libc::close(pipe_fd[1]);
                    if libc::dup2(pipe_fd[0], libc::STDIN_FILENO) == -1 {
                        eprintln!("bhshell: Could not redirect stdin");
                        libc::_exit(1);
                    }
                    libc::close(pipe_fd[0]);
                }

                let mut command_pipe = CString::new(cmd.pipe_args.join(" ")).expect("Failed to create CString");
                let status = unsafe { libc::execvp(command_pipe.as_ptr(), command_pipe.to_bytes_with_nul().as_ptr() as *const _) };
                if status == -1 {
                    eprintln!("bhshell: Failed to execute command");
                    libc::_exit(1);
                }
            }
            _ => {}
        }

        unsafe {
            libc::close(pipe_fd[0]);
            libc::close(pipe_fd[1]);
        }
        if let Some(file_name) = cmd.redirect_file_name.as_ref() {
            write_to_redirect(&redirect_fd, &cmd);
        }
        wait_for_child(pid_pipe);
        wait_for_child(pid);
    } else if let Some(_) = cmd.redirect_file_name.as_ref() {
        write_to_redirect(&redirect_fd, &cmd);
    }
    wait_for_child(pid);
    1
}

/// Changes the current directory.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_cd(args: &[String]) -> i32 {
    if args.len() != 2 {
        eprintln!("bhshell: expected argument to \"cd\" into");
        return 1;
    }
    if let Err(err) = env::set_current_dir(&args[1]) {
        eprintln!("bhshell: {}", err);
        return 1;
    }
    1
}

/// Prints help information.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_help(_args: &[String]) -> i32 {
    println!("A simple shell built to understand how processes work.");
    println!("The following functions are builtin:");
    BH_SHELL_BUILTIN_STR.iter().enumerate().for_each(|(i, &cmd)| {
        println!("\t {}. {}", i + 1, cmd);
    });
    1
}

/// Handles exit request.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_exit(_args: &[String]) -> i32 {
    0
}

/// Returns the number of built-in commands.
pub fn bhshell_num_builtins() -> i32 {
    BH_SHELL_BUILTIN_STR.len() as i32
}

/// Writes to a redirected file descriptor array.
/// In C, this took an array 'int redirect_fd[2]' and a pointer to 'command'.
pub fn write_to_redirect(redirect_fd: &[std::os::fd::RawFd; 2], cmd: &Command) {
    if redirect_fd[1] == -1 {
        return;
    }

    let mut buffer = vec![0u8; 1024];
    let mut total_written = 0;
    while total_written < cmd.args.join(" ").len() {
        let written = unsafe { libc::read(redirect_fd[0], buffer.as_mut_ptr() as *mut _, buffer.len() as _) };
        if written == -1 {
            eprintln!("bhshell: Could not read from pipe");
            break;
        }
        if written == 0 {
            break;
        }
        if unsafe { libc::write(redirect_fd[1], buffer.as_ptr() as *const _, written as _) } == -1 {
            eprintln!("bhshell: Could not write to file");
            break;
        }
        total_written += written as usize;
    }

    unsafe {
        libc::close(redirect_fd[0]);
        libc::close(redirect_fd[1]);
    }
}

fn wait_for_child(pid: pid_t) {
    let mut status = 0;
    unsafe {
        libc::waitpid(pid, &mut status, 0);
    }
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
    // No-op in Rust
}
```

### FILE: src/input.rs

```rust
use crate::dynamicarr::ArgList;
use std::ffi::CString;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::prelude::*;
use std::path::Path;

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
pub fn bhshell_read_line() -> Option<String> {
    let mut reader = BufReader::new(io::stdin());
    let mut line = String::new();
    match reader.read_line(&mut line) {
        Ok(n) if n == 0 => None,
        Ok(_) => Some(line.trim().to_string()),
        Err(_) => None,
    }
}

/// Parses a given line into a Command structure.
/// In C, this was returning a 'command*' for the allocated command.
pub fn bhshell_parse(line: &str) -> Command {
    let mut cmd = Command::default();
    let mut current_arg_type = ArgType::ARG;
    let mut current_arg = String::new();
    let mut args = ArgList::default();
    let mut pipe_args = ArgList::default();
    let mut redirect_file_name = None;

    for ch in line.chars() {
        if ch.is_whitespace() {
            if !current_arg.is_empty() {
                match current_arg_type {
                    ArgType::ARG => {
                        args.items.push(current_arg.clone());
                    }
                    ArgType::PIPE_ARG => {
                        pipe_args.items.push(current_arg.clone());
                    }
                    ArgType::REDIRECT => {
                        redirect_file_name = Some(current_arg.clone());
                    }
                }
                current_arg.clear();
            }
            current_arg_type = ArgType::ARG;
        } else if ch == '|' {
            if !current_arg.is_empty() {
                args.items.push(current_arg.clone());
            }
            args.items.push(String::from("|"));
            current_arg.clear();
            current_arg_type = ArgType::PIPE_ARG;
        } else if ch == '>' {
            if !current_arg.is_empty() {
                args.items.push(current_arg.clone());
            }
            args.items.push(String::from(">"));
            current_arg.clear();
            current_arg_type = ArgType::REDIRECT;
        } else {
            current_arg.push(ch);
        }
    }

    if !current_arg.is_empty() {
        match current_arg_type {
            ArgType::ARG => {
                args.items.push(current_arg.clone());
            }
            ArgType::PIPE_ARG => {
                pipe_args.items.push(current_arg.clone());
            }
            ArgType::REDIRECT => {
                redirect_file_name = Some(current_arg.clone());
            }
        }
    }

    cmd.args = get_args(&args);
    cmd.pipe_args = if pipe_args.items.len() > 0 {
        get_args(&pipe_args)
    } else {
        Vec::new()
    };
    cmd.redirect_file_name = redirect_file_name;
    cmd
}

/// Cleans up and destroys a Command structure.
/// In C, this took 'command* cmd' and freed its data.
pub fn destroy_command(cmd: Command) {
    // No-op in Rust
}

/// Creates and returns a new Command structure.
/// In C, this was returning a 'command*'.
pub fn new_command() -> Command {
    Command::default()
}

enum ArgType {
    ARG,
    PIPE_ARG,
    REDIRECT,
}
```

### FILE: src/main.rs

```rust
/// Entry point of the application.
/// In C, this was 'int main(void)'.
pub fn main() {
    bhshell_loop();
}
```

### FILE: src/xalloc.rs

```rust
use std::ffi::CString;
use std::os::raw::c_char;

/// Reallocates a vector of bytes to a new size.
/// In C, this was 'void* xrealloc(void* ptr, size_t size)'.
pub fn xrealloc(data: Vec<u8>, new_size: usize) -> Vec<u8> {
    if new_size == 0 {
        drop(data);
        return Vec::new();
    }

    let mut new_data = Vec::with_capacity(new_size);
    new_data.extend_from_slice(&data);
    new_data.resize(new_size, 0);
    new_data
}

/// Allocates a new vector of bytes of the specified size.
/// In C, this was 'void* xmalloc(size_t size)'.
pub fn xmalloc(size: usize) -> Vec<u8> {
    let mut data = Vec::with_capacity(size);
    data.resize(size, 0);
    data
}
```

These Rust implementations should provide the same functionality as the provided C code. Note that some C-specific features like `pipe`, `fork`, and `execvp` have been translated using Rust's `libc` crate to ensure compatibility and safety.