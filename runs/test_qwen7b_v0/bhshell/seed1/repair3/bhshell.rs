use crate::input::Command;
pub const BUF_SIZE: usize = 64;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::process::{Command as StdCommand, Stdio};
use std::sync::mpsc::channel;
use std::thread;
use crate::input::bhshell_read_line;
use crate::input::bhshell_parse;

/// Runs the main bhshell loop.
pub fn bhshell_loop() {
    let mut status = 1;

    loop {
        let pwd = std::env::var("PWD").unwrap_or_else(|_| "/".to_string());
        print!("[{}] $ ", pwd);
        std::io::stdout().flush().unwrap();

        let line = bhshell_read_line();
        let cmd = bhshell_parse(&line);

        if cmd.args.is_empty() {
            continue;
        }

        status = bhshell_execute(&mut cmd);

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

    if is_builtin(&cmd.args[0]) {
        match &cmd.args[0][..] {
            "cd" => return bhshell_cd(&cmd.args[1..]),
            "help" => return bhshell_help(&cmd.args[1..]),
            "exit" => return bhshell_exit(&cmd.args[1..]),
            _ => {}
        }
    }

    bhshell_launch(cmd)
}

/// Launches the given command.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_launch(cmd: &mut Command) -> i32 {
    let mut child = StdCommand::new(&cmd.args[0])
        .args(&cmd.args[1..])
        .stdin(if cmd.redirect_file_name.is_some() { Stdio::piped() } else { Stdio::inherit() })
        .stdout(if cmd.pipe_args.is_empty() {
            if let Some(ref filename) = cmd.redirect_file_name {
                Stdio::from(std::fs::File::create(filename).expect("Failed to create file"))
            } else {
                Stdio::inherit()
            }
        } else {
            Stdio::piped()
        })
        .stderr(Stdio::inherit())
        .spawn()
        .expect("Failed to start child process");

    if !cmd.pipe_args.is_empty() {
        let mut second_child = StdCommand::new(&cmd.pipe_args[0])
            .args(&cmd.pipe_args[1..])
            .stdin(child.stdout.take().unwrap())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("Failed to start second child process");

        let output = second_child.wait_with_output().expect("Failed to wait for second child process");
        if output.status.success() {
            let output = child.wait_with_output().expect("Failed to wait for first child process");
            if output.status.success() {
                return 1;
            } else {
                eprintln!("Error: {}", String::from_utf8_lossy(&output.stderr));
                return output.status.code().unwrap_or(-1);
            }
        } else {
            eprintln!("Error: {}", String::from_utf8_lossy(&output.stderr));
            return output.status.code().unwrap_or(-1);
        }
    } else if cmd.redirect_file_name.is_some() {
        let output = child.wait_with_output().expect("Failed to wait for child process");
        if output.status.success() {
            return 1;
        } else {
            eprintln!("Error: {}", String::from_utf8_lossy(&output.stderr));
            return output.status.code().unwrap_or(-1);
        }
    }

    let output = child.wait_with_output().expect("Failed to wait for child process");
    if output.status.success() {
        return 1;
    } else {
        eprintln!("Error: {}", String::from_utf8_lossy(&output.stderr));
        return output.status.code().unwrap_or(-1);
    }
}

/// Changes the current directory.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_cd(args: &[String]) -> i32 {
    if args.is_empty() {
        eprintln!("bhshell: expected argument to \"cd\" into");
        return 1;
    }

    if let Err(e) = std::env::set_current_dir(&args[0]) {
        eprintln!("bhshell: {}", e);
        return 1;
    }

    1
}

/// Prints help information.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_help(_args: &[String]) -> i32 {
    println!("A simple shell built to understand how processes work.");
    println!("The following functions are builtin:");
    println!("    1. cd");
    println!("    2. help");
    println!("    3. exit");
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
    unimplemented!()
}

fn is_builtin(cmd: &str) -> bool {
    ["cd", "help", "exit"].contains(&cmd)
}
