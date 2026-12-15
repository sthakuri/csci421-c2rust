### FILE: src/bhshell.rs
```rust
use crate::input::{self, Command};
use std::env;
use std::ffi::OsStr;
use std::fs::File;
use std::io::{Read, Write};
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::ptr;

const BH_SHELL_BUILTIN_STR: [&str; 3] = ["cd", "help", "exit"];
const BH_SHELL_BUILTIN_FUNC: [fn(&[String]) -> i32; 3] = [bhshell_cd, bhshell_help, bhshell_exit];

pub const BUF_SIZE: usize = 64;

/// Runs the main bhshell loop.
pub fn bhshell_loop() {
    loop {
        print!("[{}] $ ", env::var("PWD").unwrap_or_else(|_| ".".to_string()));
        io::stdout().flush().unwrap();

        let mut line = String::with_capacity(BUF_SIZE);
        io::stdin().read_line(&mut line).expect("Failed to read line");

        let mut cmd = input::bhshell_parse(&line.trim());
        if cmd.args.is_empty() {
            continue;
        }

        let status = bhshell_execute(&mut cmd);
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

    let is_builtin = BH_SHELL_BUILTIN_STR.iter().enumerate().any(|(i, &builtin)| builtin == cmd.args[0]);
    if is_builtin {
        return (BH_SHELL_BUILTIN_FUNC[BH_SHELL_BUILTIN_STR.iter().position(|&builtin| builtin == cmd.args[0]).unwrap()])(cmd.args.as_slice());
    }

    bhshell_launch(cmd)
}

/// Launches the given command.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_launch(cmd: &mut Command) -> i32 {
    let mut child = Command::new(&cmd.args[0])
        .args(&cmd.args[1..])
        .stdout(if let Some(ref filename) = cmd.redirect_file_name {
            File::create(filename).map(|f| Stdio::from(f)).ok()
        } else {
            None
        })
        .stderr(io::stderr())
        .spawn()
        .expect("Failed to launch command");

    if let Some(ref filename) = cmd.redirect_file_name {
        let mut output = String::new();
        child.stdout.take().unwrap().read_to_string(&mut output).unwrap();
        fs::write(filename, output).unwrap();
    }

    if let Some(mut pipe_child) = cmd.pipe_args.as_mut().and_then(|pipe_args| {
        let mut pipe_cmd = Command::new(&pipe_args[0])
            .args(&pipe_args[1..])
            .stdin(child.stdout.take().unwrap())
            .stdout(File::create("/dev/null").unwrap())
            .spawn()
            .ok()
        );

        if let Some(ref filename) = cmd.redirect_file_name {
            let mut output = String::new();
            pipe_cmd.stdout.take().unwrap().read_to_string(&mut output).unwrap();
            fs::write(filename, output).unwrap();
        }

        Some(pipe_cmd)
    }) {
        let status_code = pipe_child.wait().expect("Failed to wait for pipe child").code().unwrap_or(1);
        status_code
    } else {
        child.wait().expect("Failed to wait for child").code().unwrap_or(1)
    }
}

/// Changes the current directory.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_cd(args: &[String]) -> i32 {
    if args.len() < 2 {
        eprintln!("bhshell: expected argument to \"cd\" into");
        return 1;
    }

    match env::set_current_dir(&args[1]) {
        Ok(_) => 1,
        Err(e) => {
            eprintln!("{}", e);
            1
        }
    }
}

/// Prints help information.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_help(_args: &[String]) -> i32 {
    println!(
        "A simple shell built to understand how processes work.\nThe following functions are builtin:"
    );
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
pub fn bhshell_num_builtins() -> i32 {
    BH_SHELL_BUILTIN_STR.len() as i32
}

/// Writes to a redirected file descriptor array.
/// In C, this took an array 'int redirect_fd[2]' and a pointer to 'command'.
pub fn write_to_redirect(_redirect_fd: &mut [i32; 2], _cmd: &mut Command) {
    unimplemented!()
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
use crate::dynamicarr;
use std::ffi::OsStr;
use std::io::{BufRead, BufReader, Read};
use std::iter::Enumerate;
use std::slice::Iter;

/// Represents a command, including its arguments, pipe-arguments,
/// and redirection information, in a safe Rust form.
#[derive(Debug, Default)]
pub struct Command {
    pub args: Vec<String>,
    pub pipe_args: Vec<String>,
    pub redirect_file_name: Option<String>,
}

impl Command {
    /// Creates a new empty Command instance.
    pub fn new() -> Self {
        Default::default()
    }

    /// Parses a given line into a Command structure.
    /// In C, this was returning a 'command*' for the allocated command.
    pub fn parse(line: &str) -> Self {
        let mut cmd = Command::new();
        let mut chars = line.chars().peekable();
        let mut buffer = String::new();
        let mut mode = Mode::Argument;

        while let Some(c) = chars.next() {
            if c == '\n' || c == '\t' || c == ' ' {
                if !buffer.is_empty() {
                    match mode {
                        Mode::Argument => cmd.args.push(buffer),
                        Mode::PipeArgument => cmd.pipe_args.push(buffer),
                        Mode::Redirect => cmd.redirect_file_name = Some(buffer),
                    }
                    buffer.clear();
                }
                mode = Mode::Argument;
            } else if c == '|' {
                if !buffer.is_empty() {
                    match mode {
                        Mode::Argument => cmd.args.push(buffer),
                        Mode::PipeArgument => cmd.pipe_args.push(buffer),
                        Mode::Redirect => cmd.redirect_file_name = Some(buffer),
                    }
                    buffer.clear();
                }
                mode = Mode::PipeArgument;
            } else if c == '>' {
                if !buffer.is_empty() {
                    match mode {
                        Mode::Argument => cmd.args.push(buffer),
                        Mode::PipeArgument => cmd.pipe_args.push(buffer),
                        Mode::Redirect => cmd.redirect_file_name = Some(buffer),
                    }
                    buffer.clear();
                }
                mode = Mode::Redirect;
            } else {
                buffer.push(c);
            }
        }

        if !buffer.is_empty() {
            match mode {
                Mode::Argument => cmd.args.push(buffer),
                Mode::PipeArgument => cmd.pipe_args.push(buffer),
                Mode::Redirect => cmd.redirect_file_name = Some(buffer),
            }
        }

        cmd
    }

    /// Cleans up and destroys a Command structure.
    /// In C, this took 'command* cmd' and freed its data.
    pub fn destroy(self) {
        // No need to manually free memory in Rust
    }
}

enum Mode {
    Argument,
    PipeArgument,
    Redirect,
}

/// Reads a line of input from the user.
/// In C, this was returning a 'char*'.
pub fn bhshell_read_line() -> String {
    let mut reader = BufReader::new(io::stdin());
    let mut line = String::new();
    reader.read_line(&mut line).expect("Failed to read line");
    line.trim_end_matches('\n').to_string()
}

/// Parses a given line into a Command structure.
/// In C, this was returning a 'command*' for the allocated command.
pub fn bhshell_parse(line: &str) -> Command {
    Command::parse(line)
}

/// Creates and returns a new Command structure.
/// In C, this was returning a 'command*'.
pub fn new_command() -> Command {
    Command::new()
}
```

### FILE: src/main.rs
```rust
/// Entry point of the application.
/// In C, this was 'int main(void)'.
pub fn main() {
    bhshell::bhshell_loop();
}
```

### FILE: src/xalloc.rs
```rust
use std::alloc::{alloc, dealloc, handle_alloc_error, Layout};
use std::mem;
use std::ptr;

/// Reallocates a vector of bytes to a new size.
/// In C, this was 'void* xrealloc(void* ptr, size_t size)'.
pub fn xrealloc(data: Vec<u8>, new_size: usize) -> Vec<u8> {
    let old_layout = Layout::array::<u8>(data.len()).unwrap();
    let new_layout = Layout::array::<u8>(new_size).unwrap();
    let ptr = unsafe { realloc(ptr::addr_of!(data[0]), old_layout, new_layout.size()) };

    if ptr.is_null() {
        handle_alloc_error(new_layout);
    }

    unsafe { Vec::from_raw_parts(ptr as *mut u8, new_size, new_size) }
}

/// Allocates a new vector of bytes of the specified size.
/// In C, this was 'void* xmalloc(size_t size)'.
pub fn xmalloc(size: usize) -> Vec<u8> {
    let layout = Layout::array::<u8>(size).unwrap();
    let ptr = unsafe { alloc(layout) };

    if ptr.is_null() {
        handle_alloc_error(layout);
    }

    unsafe { Vec::from_raw_parts(ptr as *mut u8, size, size) }
}
```