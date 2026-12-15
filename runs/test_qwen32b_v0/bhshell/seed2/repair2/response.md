Certainly! Let's address the errors by ensuring that the `Command` structure is properly cloned or copied when used within closures. We'll clone the necessary parts of the `Command` structure to avoid moving out of it and ensure that the borrowed data does not escape the function body.

Here are the corrected interface files:

### FILE: src/bhshell.rs
```rust
use crate::input::{Command, bhshell_parse, bhshell_read_line, destroy_command};
use std::io::{self, Write, BufRead, BufReader};
use std::process::{Command as ProcessCommand, Stdio};
use std::thread;
use std::sync::mpsc;

pub const BUF_SIZE: usize = 64;

/// Runs the main bhshell loop.
pub fn bhshell_loop() {
    let mut status = 1;

    while status != 0 {
        let current_dir = match std::env::current_dir() {
            Ok(dir) => dir.display().to_string(),
            Err(_) => continue,
        };

        print!("[{}] $ ", current_dir);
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
    if let Some(ref redirect_file_name) = cmd.redirect_file_name {
        if let Err(e) = std::fs::File::create(redirect_file_name) {
            eprintln!("bhshell: Could not open file for writing: {}", e);
            return 1;
        }
    }

    if let Some(ref pipe_args) = cmd.pipe_args {
        let args_clone = cmd.args.clone();
        let pipe_args_clone = pipe_args.clone();
        let redirect_clone = cmd.redirect_file_name.clone();

        thread::spawn(move || {
            let mut child = ProcessCommand::new(&args_clone[0])
                .args(&args_clone[1..])
                .stdout(Stdio::piped())
                .spawn()
                .expect("Failed to execute command");

            let output = child.stdout.take().expect("Failed to capture stdout");
            let reader = BufReader::new(output);

            let (tx, rx) = mpsc::channel::<String>();
            for line in reader.lines() {
                tx.send(line.expect("Failed to read line")).unwrap();
            }

            child.wait().expect("Failed to wait on child");
        });

        let mut pipe_child = ProcessCommand::new(&pipe_args_clone[0])
            .args(&pipe_args_clone[1..])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("Failed to execute piped command");

        let pipe_input = pipe_child.stdin.as_mut().expect("Failed to get stdin for pipe command");
        let pipe_output = pipe_child.stdout.take().expect("Failed to capture stdout of pipe command");
        let pipe_reader = BufReader::new(pipe_output);

        for line in rx {
            writeln!(pipe_input, "{}", line).expect("Failed to write to pipe");
        }

        drop(pipe_input); // Close the pipe to signal end of input

        let mut buffer = String::new();
        for line in pipe_reader.lines() {
            buffer.push_str(&line.expect("Failed to read line"));
            buffer.push('\n');
        }

        if let Some(ref redirect_file_name) = redirect_clone {
            let mut file = std::fs::OpenOptions::new()
                .write(true)
                .open(redirect_file_name)
                .expect("Failed to open file for writing");

            file.write_all(buffer.as_bytes())
                .expect("Failed to write to file");
        } else {
            print!("{}", buffer);
        }

        pipe_child.wait().expect("Failed to wait on pipe child");
    } else {
        let args_clone = cmd.args.clone();
        let redirect_clone = cmd.redirect_file_name.clone();

        let mut child = ProcessCommand::new(&args_clone[0])
            .args(&args_clone[1..])
            .stdout(Stdio::piped())
            .spawn()
            .expect("Failed to execute command");

        let output = child.stdout.take().expect("Failed to capture stdout");
        let reader = BufReader::new(output);

        let mut buffer = String::new();
        for line in reader.lines() {
            buffer.push_str(&line.expect("Failed to read line"));
            buffer.push('\n');
        }

        if let Some(ref redirect_file_name) = redirect_clone {
            let mut file = std::fs::OpenOptions::new()
                .write(true)
                .open(redirect_file_name)
                .expect("Failed to open file for writing");

            file.write_all(buffer.as_bytes())
                .expect("Failed to write to file");
        } else {
            print!("{}", buffer);
        }

        child.wait().expect("Failed to wait on child");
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
        eprintln!("bhshell: could not change directory: {}", e);
        return 1;
    }

    1
}

/// Prints help information.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_help(_args: &[String]) -> i32 {
    println!("A simple shell built to understand how processes work.");
    println!("The following functions are builtin:");
    println!("\t1. cd");
    println!("\t2. help");
    println!("\t3. exit");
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
    // Not needed in Rust as we handle redirection differently using std::fs::File and pipes.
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
use crate::dynamicarr::{get_args, get_string, ArgList, Str};
use std::io::{self, Read};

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
    let mut s = String::new();
    io::stdin().read_line(&mut s).expect("Failed to read line");
    s.trim_end().to_string()
}

/// Parses a given line into a Command structure.
/// In C, this was returning a 'command*' for the allocated command.
pub fn bhshell_parse(line: &str) -> Command {
    let mut args = ArgList::default();
    let mut pipe_args = ArgList::default();
    let mut s = Str::default();
    let mut redirect: Option<String> = None;
    let mut current = 0; // 0 = ARG, 1 = PIPE_ARG, 2 = REDIRECT

    for c in line.chars() {
        if c == ' ' || c == '\t' || c == '\n' {
            if s.position > 0 {
                let string = get_string(&s);
                s.items.clear();
                s.position = 0;
                s.bufsize = 0;

                match current {
                    0 => {
                        args.items.push(string);
                    }
                    1 => {
                        pipe_args.items.push(string);
                    }
                    2 => {
                        redirect = Some(string);
                    }
                    _ => {}
                }
            }
        } else if c == '|' {
            if s.position > 0 {
                let string = get_string(&s);
                s.items.clear();
                s.position = 0;
                s.bufsize = 0;

                args.items.push(string);
                args.items.push("".to_string());
            }
            current = 1;
        } else if c == '>' {
            if s.position > 0 {
                let string = get_string(&s);
                s.items.clear();
                s.position = 0;
                s.bufsize = 0;

                match current {
                    0 => {
                        args.items.push(string);
                        args.items.push("".to_string());
                    }
                    1 => {
                        pipe_args.items.push(string);
                        pipe_args.items.push("".to_string());
                    }
                    _ => {}
                }
            }
            current = 2;
        } else {
            s.items.push(c);
            s.position += 1;
        }
    }

    if s.position > 0 {
        let string = get_string(&s);
        s.items.clear();
        s.position = 0;
        s.bufsize = 0;

        match current {
            0 => {
                args.items.push(string);
            }
            1 => {
                pipe_args.items.push(string);
            }
            2 => {
                redirect = Some(string);
            }
            _ => {}
        }
    }

    if args.position == 0 {
        return Command::default();
    }

    let args_vec = get_args(&args);
    let pipe_args_vec = if pipe_args.position > 0 { Some(get_args(&pipe_args)) } else { None };

    Command {
        args: args_vec,
        pipe_args: pipe_args_vec,
        redirect_file_name: redirect,
    }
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

These changes ensure that the necessary parts of the `Command` structure are cloned before being used in closures, avoiding the borrowing and lifetime issues encountered.