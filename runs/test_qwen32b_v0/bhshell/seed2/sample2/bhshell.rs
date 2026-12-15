use crate::input::Command;
use std::env;
use std::fs::File;
use std::io::{self, Write};
use std::process::{Command as ProcessCommand, Stdio};
use std::sync::mpsc;
use std::thread;

pub const BUF_SIZE: usize = 64;

/// Runs the main bhshell loop.
pub fn bhshell_loop() {
    loop {
        let dir = env::current_dir().unwrap_or_else(|_| "/".into());
        print!("[{}] $ ", dir.display());
        io::stdout().flush().unwrap();

        let line = bhshell_read_line();
        let mut cmd = bhshell_parse(&line);
        if cmd.args.is_empty() {
            println!("Invalid Command");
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

    let builtins = ["cd", "help", "exit"];
    match cmd.args[0].as_str() {
        "cd" => bhshell_cd(&cmd.args),
        "help" => bhshell_help(&cmd.args),
        "exit" => bhshell_exit(&cmd.args),
        _ => bhshell_launch(cmd),
    }
}

/// Launches the given command.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_launch(cmd: &mut Command) -> i32 {
    let mut child = ProcessCommand::new(&cmd.args[0])
        .args(&cmd.args[1..])
        .stdout(Stdio::piped())
        .spawn()
        .expect("Failed to execute command");

    if let Some(ref pipe_args) = cmd.pipe_args {
        let mut pipe_child = ProcessCommand::new(&pipe_args[0])
            .args(&pipe_args[1..])
            .stdin(child.stdout.take().unwrap())
            .stdout(Stdio::piped())
            .spawn()
            .expect("Failed to execute piped command");

        if let Some(ref redirect_file_name) = cmd.redirect_file_name {
            let output = pipe_child.wait_with_output().expect("Failed to read pipe output");
            let mut file = File::create(redirect_file_name).expect("Failed to open file");
            file.write_all(&output.stdout).expect("Failed to write to file");
        } else {
            let output = pipe_child.wait_with_output().expect("Failed to read pipe output");
            io::stdout().write_all(&output.stdout).expect("Failed to write to stdout");
        }
    } else if let Some(ref redirect_file_name) = cmd.redirect_file_name {
        let output = child.wait_with_output().expect("Failed to read command output");
        let mut file = File::create(redirect_file_name).expect("Failed to open file");
        file.write_all(&output.stdout).expect("Failed to write to file");
    } else {
        let output = child.wait_with_output().expect("Failed to read command output");
        io::stdout().write_all(&output.stdout).expect("Failed to write to stdout");
    }

    1
}

/// Changes the current directory.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_cd(args: &[String]) -> i32 {
    if args.len() < 2 {
        eprintln!("bhshell: expected argument to \"cd\" into");
    } else {
        env::set_current_dir(&args[1]).map_err(|e| eprintln!("bhshell: {}", e)).ok();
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
pub fn write_to_redirect(_redirect_fd: &mut [i32; 2], _cmd: &mut Command) {
    // In Rust, we handle redirection through the standard library's process API.
}
