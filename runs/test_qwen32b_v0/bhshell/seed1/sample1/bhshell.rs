use crate::input::{bhshell_parse, bhshell_read_line, Command};
use std::process::{self, Command as ProcessCommand, Stdio};
use std::fs::File;
use std::io::{self, Write};

pub const BUF_SIZE: usize = 64;

/// Runs the main bhshell loop.
pub fn bhshell_loop() {
    let mut status = 1;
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

        status = bhshell_execute(&mut cmd);
    }
}

/// Executes the given command.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_execute(cmd: &mut Command) -> i32 {
    if cmd.args.is_empty() {
        return 1;
    }

    let builtins = ["cd", "help", "exit"];
    let builtin_funcs = [bhshell_cd, bhshell_help, bhshell_exit];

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
    let mut child = ProcessCommand::new(&cmd.args[0])
        .args(&cmd.args[1..]);

    if let Some(ref pipe_args) = cmd.pipe_args {
        let mut pipe_child = ProcessCommand::new(&pipe_args[0])
            .args(&pipe_args[1..])
            .stdin(Stdio::piped())
            .spawn()
            .expect("Failed to spawn pipe child process");

        let pipe_stdin = pipe_child.stdin.take().unwrap();
        child.stdout(Stdio::from(pipe_stdin));
        let pipe_status = pipe_child.wait().expect("Failed to wait on pipe child process");

        if !pipe_status.success() {
            eprintln!("Pipe command failed with status: {}", pipe_status);
            return 1;
        }
    }

    let mut child = child.spawn().expect("Failed to spawn child process");

    if let Some(ref redirect_file_name) = cmd.redirect_file_name {
        let file = File::create(redirect_file_name).expect("Failed to create redirect file");
        child.stdout(Stdio::from(file));
    }

    let status = child.wait().expect("Failed to wait on child process");

    if !status.success() {
        eprintln!("Command failed with status: {}", status);
        return 1;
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
        eprintln!("bhshell: {}", e);
    }
    1
}

/// Prints help information.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_help(_args: &[String]) -> i32 {
    println!("A simple shell built to understand how processes work.");
    println!("The following functions are builtin:");
    for (i, &builtin) in ["cd", "help", "exit"].iter().enumerate() {
        println!("\t{}. {}", i + 1, builtin);
    }
    1
}

/// Handles exit request.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_exit(_args: &[String]) -> i32 {
    process::exit(0);
}

/// Returns the number of built-in commands.
pub fn bhshell_num_builtins() -> i32 {
    3
}

/// Writes to a redirected file descriptor array.
/// In C, this took an array 'int redirect_fd[2]' and a pointer to 'command'.
pub fn write_to_redirect(_redirect_fd: &mut [i32; 2], _cmd: &mut Command) {
    // This function is no longer needed in Rust due to the use of File and Pipe APIs.
}
