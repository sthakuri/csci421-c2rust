use crate::input::Command;
use std::env;
use std::fs::File;
use std::io::{self, Write};
use std::process::{Command as ProcessCommand, Stdio};

pub const BUF_SIZE: usize = 64;
/// Runs the main bhshell loop.
pub fn bhshell_loop() {
    let mut status = 1;

    while status != 0 {
        match env::current_dir() {
            Ok(dir) => print!("[{}] $ ", dir.display()),
            Err(e) => {
                eprintln!("Failed to get current directory: {}", e);
                std::process::exit(1);
            }
        }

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
        .stdin(Stdio::inherit())
        .stdout(if cmd.redirect_file_name.is_some() { Stdio::piped() } else { Stdio::inherit() })
        .spawn()
        .expect("Failed to execute command");

    let mut output = None;
    if let Some(ref redirect_file_name) = cmd.redirect_file_name {
        output = Some(child.stdout.take().unwrap());
    }

    if let Some(ref pipe_args) = cmd.pipe_args {
        let mut pipe_child = ProcessCommand::new(&pipe_args[0])
            .args(&pipe_args[1..])
            .stdin(if output.is_some() { Stdio::piped() } else { Stdio::inherit() })
            .stdout(Stdio::inherit())
            .spawn()
            .expect("Failed to execute piped command");

        if let Some(mut output) = output {
            let mut pipe_input = pipe_child.stdin.as_mut().unwrap();
            io::copy(&mut output, &mut pipe_input).expect("Failed to copy output to pipe input");
        }

        pipe_child.wait().expect("Failed to wait for pipe command");
    }

    if let Some(mut output) = output {
        let mut file = File::create(cmd.redirect_file_name.as_ref().unwrap()).expect("Failed to open redirect file");
        io::copy(&mut output, &mut file).expect("Failed to write to redirect file");
    }

    child.wait().expect("Failed to wait for command").success() as i32
}

/// Changes the current directory.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_cd(args: &[String]) -> i32 {
    if args.len() < 2 {
        eprintln!("bhshell: expected argument to \"cd\" into\n");
    } else {
        match env::set_current_dir(&args[1]) {
            Ok(_) => {}
            Err(e) => eprintln!("bhshell: {}: {}", args[1], e),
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
    for (i, &builtin) in builtins.iter().enumerate() {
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
    // Rust does not require manual redirection handling as in C
    unimplemented!()
}

/// Reads a line of input from the user.
/// In C, this was returning a 'char*'.
fn bhshell_read_line() -> String {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");
    input.trim_end().to_string()
}

/// Parses a given line into a Command structure.
/// In C, this was returning a 'command*' for the allocated command.
fn bhshell_parse(line: &str) -> Command {
    let mut cmd = new_command();
    let mut args = line.split_whitespace();
    let mut arg = args.next().unwrap_or_default().to_string();

    if arg.contains('|') || arg.contains('>') {
        let parts: Vec<&str> = line.split(|c| c == '|' || c == '>').collect();
        let mut current_args = &parts[0];
        if current_args.ends_with(' ') {
            current_args = &current_args[..current_args.len() - 1];
        }
        cmd.args = current_args.split_whitespace().map(|s| s.to_string()).collect();

        if parts.len() > 1 {
            if parts[1].starts_with(' ') {
                cmd.pipe_args = parts[1][1..].split_whitespace().map(|s| s.to_string()).collect();
            } else {
                cmd.pipe_args = parts[1].split_whitespace().map(|s| s.to_string()).collect();
            }
        }

        if parts.len() > 2 {
            cmd.redirect_file_name = Some(parts[2].trim().to_string());
        }
    } else {
        cmd.args = arg.split_whitespace().map(|s| s.to_string()).collect();
    }

    cmd
}

/// Cleans up and destroys a Command structure.
/// In C, this took 'command* cmd' and freed its data.
fn destroy_command(_cmd: Command) {
    // No need to manually free memory in Rust
}

/// Creates and returns a new Command structure.
/// In C, this was returning a 'command*'.
fn new_command() -> Command {
    Command::default()
}
