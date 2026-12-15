### FILE: src/bhshell.rs

```rust
use crate::input::{Command, destroy_command};
use std::ffi::OsStr;
use std::fs::File;
use std::io::{self, Write};
use std::os::unix::prelude::*;
use std::path::Path;
use std::process::{Command as StdCommand, Stdio};

const BH_SHELL_BUILTIN_STR: [&str; 3] = ["cd", "help", "exit"];
const BH_SHELL_BUILTIN_FUNC: [fn(&mut Command) -> i32; 3] = [
    bhshell_cd,
    bhshell_help,
    bhshell_exit,
];

pub fn bhshell_loop() {
    loop {
        let pwd = std::env::current_dir().unwrap_or_else(|_| "/".into());
        print!("[{}] $ ", pwd.display());
        io::stdout().flush().unwrap();

        match bhshell_read_line() {
            Some(line) => match bhshell_parse(&line) {
                Some(mut cmd) => {
                    let status = bhshell_execute(&mut cmd);
                    destroy_command(cmd);
                    if status == 0 {
                        break;
                    }
                }
                None => println!("Invalid Command"),
            },
            None => break,
        }
    }
}

pub fn bhshell_execute(cmd: &mut Command) -> i32 {
    if cmd.args.is_empty() {
        return 1;
    }

    for (&builtin, &func) in BH_SHELL_BUILTIN_STR.iter().zip(BH_SHELL_BUILTIN_FUNC.iter()) {
        if cmd.args[0] == builtin {
            return func(cmd);
        }
    }
    bhshell_launch(cmd)
}

pub fn bhshell_launch(cmd: &mut Command) -> i32 {
    let mut args_iter = cmd.args.iter().peekable();
    let mut cmd_process = StdCommand::new(&args_iter.next().unwrap());

    for arg in args_iter {
        cmd_process.arg(arg);
    }

    if let Some(pipe_args) = &cmd.pipe_args {
        let (mut reader, writer) = os::unix::net::UnixStream::pair().unwrap();
        let mut pipe_cmd_process = StdCommand::new(&pipe_args[0]);

        for arg in &pipe_args[1..] {
            pipe_cmd_process.arg(arg);
        }

        cmd_process.stdout(Stdio::piped());
        pipe_cmd_process.stdin(Stdio::piped());

        let mut parent_pid = std::process::id() as libc::pid_t;
        let mut child_pid = unsafe { libc::fork() };

        if child_pid == 0 {
            parent_pid = unsafe { libc::getppid() };
            child_pid = unsafe { libc::fork() };
        }

        if child_pid == 0 {
            if let Some(file_name) = &cmd.redirect_file_name {
                let mut file = File::create(file_name).unwrap();
                file.write_all(&writer.take().unwrap()).unwrap();
            }

            if parent_pid == std::process::id() as libc::pid_t {
                drop(writer);
                drop(reader);
            }

            if let Err(e) = pipe_cmd_process.stderr(Stdio::piped()).spawn() {
                eprintln!("Error creating child process: {}", e);
                std::process::exit(1);
            }

            if let Err(e) = pipe_cmd_process.stdin(Stdio::from(writer)).spawn() {
                eprintln!("Error creating child process: {}", e);
                std::process::exit(1);
            }

            if let Err(e) = pipe_cmd_process.stdout(Stdio::from(reader)).spawn() {
                eprintln!("Error creating child process: {}", e);
                std::process::exit(1);
            }

            if let Err(e) = cmd_process.stderr(Stdio::piped()).spawn() {
                eprintln!("Error creating child process: {}", e);
                std::process::exit(1);
            }

            if let Err(e) = cmd_process.stdin(Stdio::null()).spawn() {
                eprintln!("Error creating child process: {}", e);
                std::process::exit(1);
            }

            if let Err(e) = cmd_process.stdout(Stdio::null()).spawn() {
                eprintln!("Error creating child process: {}", e);
                std::process::exit(1);
            }

            if let Err(e) = pipe_cmd_process.wait().unwrap_err() {
                eprintln!("Error waiting for child process: {}", e);
                std::process::exit(1);
            }

            if let Err(e) = cmd_process.wait().unwrap_err() {
                eprintln!("Error waiting for child process: {}", e);
                std::process::exit(1);
            }

            std::process::exit(0);
        } else if child_pid < 0 {
            eprintln!("Error creating child process");
            std::process::exit(1);
        }

        drop(writer);
        drop(reader);

        if parent_pid == std::process::id() as libc::pid_t {
            if let Err(e) = pipe_cmd_process.wait().unwrap_err() {
                eprintln!("Error waiting for child process: {}", e);
                std::process::exit(1);
            }

            if let Err(e) = cmd_process.wait().unwrap_err() {
                eprintln!("Error waiting for child process: {}", e);
                std::process::exit(1);
            }
        }
    }

    if let Some(file_name) = &cmd.redirect_file_name {
        let mut file = File::create(file_name).unwrap();
        let output = cmd_process.output().expect("Failed to execute command");
        file.write_all(&output.stdout).expect("Failed to write to file");
    }

    cmd_process.status().map_or(-1, |status| status.code().unwrap_or(-1))
}

pub fn bhshell_cd(args: &mut Command) -> i32 {
    if args.args.len() != 2 {
        eprintln!("Expected argument to \"cd\"");
        return 1;
    }

    if let Err(e) = std::env::set_current_dir(&args.args[1]) {
        eprintln!("Error changing directory: {}", e);
        return 1;
    }

    1
}

pub fn bhshell_help(_args: &mut Command) -> i32 {
    println!("A simple shell built to understand how processes work.");
    println!("The following functions are builtin:");
    for (i, &builtin) in BH_SHELL_BUILTIN_STR.iter().enumerate() {
        println!("\t {} {}", i + 1, builtin);
    }
    1
}

pub fn bhshell_exit(_args: &mut Command) -> i32 {
    0
}

pub fn bhshell_num_builtins() -> i32 {
    BH_SHELL_BUILTIN_STR.len() as i32
}

pub fn write_to_redirect(redirect_fd: &mut [i32; 2], cmd: &mut Command) {
    let mut file = File::create(cmd.redirect_file_name.as_ref().unwrap()).unwrap();
    let output = std::process::Command::new(cmd.args[0])
        .args(&cmd.args[1..])
        .output()
        .expect("Failed to execute command");
    file.write_all(&output.stdout).expect("Failed to write to file");
}
```

### FILE: src/dynamicarr.rs

```rust
use crate::xalloc::{xmalloc, xrealloc};

#[derive(Debug, Default)]
pub struct ArgList {
    pub items: Vec<String>,
    pub position: usize,
    pub bufsize: usize,
}

#[derive(Debug, Default)]
pub struct Str {
    pub items: String,
    pub position: usize,
    pub bufsize: usize,
}

pub const DA_BUFFER_SIZE: usize = 16;

pub fn get_args(l: &ArgList) -> Vec<String> {
    l.items.clone()
}

pub fn get_string(s: &Str) -> String {
    s.items.clone()
}

pub fn destroy_args(args: Vec<String>) {
    for arg in args {
        drop(arg);
    }
}
```

### FILE: src/input.rs

```rust
use crate::dynamicarr::{ArgList, get_args, get_string, destroy_args};
use std::ffi::OsStr;
use std::io::{self, Read};

#[derive(Debug, Default)]
pub struct Command {
    pub args: Vec<String>,
    pub pipe_args: Vec<String>,
    pub redirect_file_name: Option<String>,
}

pub fn bhshell_read_line() -> Option<String> {
    let mut buffer = String::with_capacity(BUF_SIZE);
    io::stdin().read_line(&mut buffer)?;
    Some(buffer.trim().to_string())
}

pub fn bhshell_parse(line: &str) -> Option<Command> {
    let mut args: Vec<String> = Vec::new();
    let mut pipe_args: Vec<String> = Vec::new();
    let mut redirect = None;
    let mut state = State::Argument;

    for token in line.split_whitespace() {
        match state {
            State::Argument => {
                if token == "|" {
                    args.push(token.to_string());
                    state = State::PipeArgument;
                } else if token == ">" {
                    args.push(token.to_string());
                    state = State::Redirect;
                } else {
                    args.push(token.to_string());
                }
            }
            State::PipeArgument => {
                if token == ">" {
                    pipe_args.push(token.to_string());
                    state = State::Redirect;
                } else {
                    pipe_args.push(token.to_string());
                    state = State::PipeArgument;
                }
            }
            State::Redirect => {
                redirect = Some(token.to_string());
                state = State::Argument;
            }
        }
    }

    if !args.is_empty() {
        Some(Command {
            args,
            pipe_args,
            redirect_file_name: redirect,
        })
    } else {
        None
    }
}

pub fn destroy_command(cmd: Command) {
    destroy_args(cmd.args);
    destroy_args(cmd.pipe_args);
    drop(cmd.redirect_file_name);
}

pub fn new_command() -> Command {
    Command::default()
}

enum State {
    Argument,
    PipeArgument,
    Redirect,
}
```

### FILE: src/main.rs

```rust
use crate::bhshell::bhshell_loop;

fn main() {
    bhshell_loop();
}
```

### FILE: src/xalloc.rs

```rust
use std::alloc::{GlobalAlloc, Layout, System};
use std::error::Error;

struct XAlloc;

unsafe impl GlobalAlloc for XAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = System.alloc(layout);
        if ptr.is_null() {
            eprintln!("Allocation error");
            std::process::exit(1);
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout);
    }
}

fn xmalloc(size: usize) -> Vec<u8> {
    let layout = Layout::array::<u8>(size).unwrap();
    unsafe { Box::from_raw(GlobalAlloc::alloc(XAlloc, layout) as *mut [u8; size]).to_vec() }
}

fn xrealloc(data: Vec<u8>, new_size: usize) -> Vec<u8> {
    let old_layout = Layout::array::<u8>(data.len()).unwrap();
    let new_layout = Layout::array::<u8>(new_size).unwrap();
    let ptr = unsafe { GlobalAlloc::realloc(XAlloc, data.into_boxed_slice().into_raw(), new_layout) };
    if ptr.is_null() {
        eprintln!("Reallocation error");
        std::process::exit(1);
    }
    unsafe { Box::from_raw(ptr as *mut [u8; new_size]).to_vec() }
}
```