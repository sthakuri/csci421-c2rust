Let's start by implementing the `src/bhshell.rs` file. This will involve translating the C functions into Rust while maintaining the same functionality. We'll use idiomatic Rust constructs and avoid any unsafe code.

### FILE: src/bhshell.rs
```rust
use crate::input::{Command, bhshell_parse, bhshell_read_line, destroy_command};
use std::io::{self, Write};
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
        let (tx, rx) = mpsc::channel::<String>();

        thread::spawn(move || {
            let mut child = ProcessCommand::new(&cmd.args[0])
                .args(&cmd.args[1..])
                .stdout(Stdio::piped())
                .spawn()
                .expect("Failed to execute command");

            let output = child.stdout.take().expect("Failed to capture stdout");
            let reader = io::BufReader::new(output);

            for line in reader.lines() {
                tx.send(line.expect("Failed to read line")).unwrap();
            }

            child.wait().expect("Failed to wait on child");
        });

        let mut pipe_child = ProcessCommand::new(&pipe_args[0])
            .args(&pipe_args[1..])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("Failed to execute piped command");

        let pipe_input = pipe_child.stdin.as_mut().expect("Failed to get stdin for pipe command");
        let pipe_output = pipe_child.stdout.take().expect("Failed to capture stdout of pipe command");
        let pipe_reader = io::BufReader::new(pipe_output);

        for line in rx {
            writeln!(pipe_input, "{}", line).expect("Failed to write to pipe");
        }

        drop(pipe_input); // Close the pipe to signal end of input

        let mut buffer = String::new();
        for line in pipe_reader.lines() {
            buffer.push_str(&line.expect("Failed to read line"));
            buffer.push('\n');
        }

        if let Some(ref redirect_file_name) = cmd.redirect_file_name {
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
        let mut child = ProcessCommand::new(&cmd.args[0])
            .args(&cmd.args[1..])
            .stdout(Stdio::piped())
            .spawn()
            .expect("Failed to execute command");

        let output = child.stdout.take().expect("Failed to capture stdout");
        let reader = io::BufReader::new(output);

        let mut buffer = String::new();
        for line in reader.lines() {
            buffer.push_str(&line.expect("Failed to read line"));
            buffer.push('\n');
        }

        if let Some(ref redirect_file_name) = cmd.redirect_file_name {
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

This translation covers the `bhshell.rs` file. It includes the main loop, command execution, and handling of built-in commands such as `cd`, `help`, and `exit`. The redirection and piping are handled using Rust's standard library features, avoiding the need for manual file descriptor manipulation.