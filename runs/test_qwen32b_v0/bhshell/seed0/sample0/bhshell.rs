use crate::input::Command;
use std::process::{Command as ProcessCommand, Stdio};
use std::io::{self, Write};
use std::fs::File;
use std::path::Path;

pub const BUF_SIZE: usize = 64;

/// Runs the main bhshell loop.
pub fn bhshell_loop() {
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

        let status = bhshell_execute(&mut cmd);
        destroy_command(cmd);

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
        .stdout(Stdio::piped())
        .spawn()
        .expect("Failed to execute command");

    let mut pipe_child = None;
    if !cmd.pipe_args.is_empty() {
        pipe_child = Some(
            ProcessCommand::new(&cmd.pipe_args[0])
                .args(&cmd.pipe_args[1..])
                .stdin(child.stdout.take().unwrap())
                .stdout(Stdio::piped())
                .spawn()
                .expect("Failed to execute piped command"),
        );
    }

    let output = if let Some(mut pipe_child) = pipe_child {
        let output = pipe_child.wait_with_output().expect("Failed to read pipe output");
        pipe_child.wait().expect("Failed to wait on pipe child");
        output
    } else {
        child.wait_with_output().expect("Failed to read command output")
    };

    if let Some(ref file_name) = cmd.redirect_file_name {
        let mut file = File::create(Path::new(file_name)).expect("Failed to create file");
        file.write_all(&output.stdout).expect("Failed to write to file");
    }

    output.status.success() as i32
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
        return 1;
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
    // This function is handled by the `bhshell_launch` function in Rust.
}
