use crate::input::{Command, new_command, bhshell_read_line, bhshell_parse, destroy_command};
use std::process::{Command as ProcessCommand, Stdio};
use std::io::{self, Write};
use std::fs::File;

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
    let mut child = ProcessCommand::new(&cmd.args[0])
        .args(&cmd.args[1..]);

    if let Some(ref pipe_args) = cmd.pipe_args {
        let mut child2 = ProcessCommand::new(&pipe_args[0])
            .args(&pipe_args[1..])
            .stdin(Stdio::piped())
            .spawn()
            .expect("Failed to spawn second child process");

        child.stdout(Stdio::piped());
        let mut child = child.spawn().expect("Failed to spawn first child process");

        let stdout = child.stdout.take().unwrap();
        let stdin = child2.stdin.take().unwrap();
        std::thread::spawn(move || {
            let _ = io::copy(&mut stdout.lock(), &mut stdin.lock());
        });

        let status = child.wait().expect("Failed to wait on first child process");
        let _ = child2.wait().expect("Failed to wait on second child process");
        if !status.success() {
            eprintln!("bhshell: command failed");
        }
        return 1;
    } else if let Some(ref redirect_file) = cmd.redirect_file_name {
        let file = File::create(redirect_file).expect("Failed to create redirect file");
        child.stdout(file);
    }

    let status = child.spawn().expect("Failed to spawn child process").wait().expect("Failed to wait on child process");
    if !status.success() {
        eprintln!("bhshell: command failed");
    }
    1
}

/// Changes the current directory.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_cd(args: &[String]) -> i32 {
    if args.len() < 2 {
        eprintln!("bhshell: expected argument to \"cd\" into");
    } else {
        if let Err(e) = std::env::set_current_dir(&args[1]) {
            eprintln!("bhshell: {}", e);
        }
    }
    1
}

/// Prints help information.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_help(_args: &[String]) -> i32 {
    println!("A simple shell built to understand how processes work.");
    println!("The following functions are builtin:");

    let builtins = vec!["cd", "help", "exit"];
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
    // This function is not needed in Rust as we handle redirection differently.
}
