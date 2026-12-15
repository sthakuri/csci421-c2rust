use crate::input::{Command, bhshell_parse, destroy_command};
use std::process::{Command as ProcessCommand, Stdio};
use std::io::{self, Write};
use std::fs::File;

pub const BUF_SIZE: usize = 64;

/// Runs the main bhshell loop.
pub fn bhshell_loop() {
    let mut status = 1;

    while status != 0 {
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
    let builtin_funcs: [&dyn Fn(&[String]) -> i32; 3] = [&bhshell_cd, &bhshell_help, &bhshell_exit];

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
    let mut child = ProcessCommand::new(&cmd.args[0]);

    child.args(&cmd.args[1..]);

    if let Some(ref pipe_args) = cmd.pipe_args {
        let mut pipe_child = ProcessCommand::new(&pipe_args[0]);
        pipe_child.args(&pipe_args[1..]);

        let (mut reader, mut writer) = os_pipe::pipe().unwrap();
        child.stdout(writer);
        pipe_child.stdin(reader);

        match child.spawn() {
            Ok(mut child_process) => {
                match pipe_child.spawn() {
                    Ok(pipe_child_process) => {
                        child_process.wait().unwrap();
                        pipe_child_process.wait().unwrap();
                    }
                    Err(e) => eprintln!("bhshell: Could not create child process: {}", e),
                }
            }
            Err(e) => eprintln!("bhshell: Could not create child process: {}", e),
        }
    } else {
        let mut child = match child.spawn() {
            Ok(child) => child,
            Err(e) => {
                eprintln!("bhshell: Could not create child process: {}", e);
                return 1;
            }
        };

        if let Some(ref redirect_file_name) = cmd.redirect_file_name {
            let output = child.output().expect("Failed to execute command");
            let mut file = File::create(redirect_file_name).expect("Could not open file");
            file.write_all(&output.stdout).expect("Could not write to file");
        } else {
            child.wait().unwrap();
        }
    }

    1
}

/// Changes the current directory.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_cd(args: &[String]) -> i32 {
    if args.len() < 2 {
        eprintln!("bhshell: expected argument to \"cd\" into");
    } else if std::env::set_current_dir(&args[1]).is_err() {
        eprintln!("bhshell: could not change directory to {}", &args[1]);
    }
    1
}

/// Prints help information.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_help(_args: &[String]) -> i32 {
    println!("A simple shell built to understand how processes work.");
    println!("The following functions are builtin:");

    for (i, &builtin) in ["cd", "help", "exit"].iter().enumerate() {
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
    unimplemented!() // Not needed in this translation due to using Rust's File API
}

/// Reads a line of input from the user.
/// In C, this was returning a 'char*'.
fn bhshell_read_line() -> String {
    let mut line = String::new();
    io::stdin().read_line(&mut line).expect("Failed to read line");
    line.trim_end().to_string()
}
