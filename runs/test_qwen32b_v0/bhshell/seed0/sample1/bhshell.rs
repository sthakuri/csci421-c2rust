use crate::input::{Command, new_command, destroy_command};
use std::process::{Command as ProcessCommand, Stdio};
use std::fs::File;
use std::io::{self, Write};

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

    let builtins = ["cd", "help", "exit"];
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
    let mut child = if let Some(pipe_cmd) = &cmd.pipe_args {
        let mut left_cmd = ProcessCommand::new(&cmd.args[0]);
        left_cmd.args(&cmd.args[1..]).stdout(Stdio::piped());

        let mut right_cmd = ProcessCommand::new(&pipe_cmd[0]);
        right_cmd.args(&pipe_cmd[1..]).stdin(left_cmd.stdout.unwrap());

        right_cmd.spawn().expect("Failed to execute command")
    } else {
        let mut cmd = ProcessCommand::new(&cmd.args[0]);
        cmd.args(&cmd.args[1..]);

        if let Some(file) = &cmd.redirect_file_name {
            let file = File::create(file).expect("Failed to create file for redirection");
            cmd.stdout(file);
        }

        cmd.spawn().expect("Failed to execute command")
    };

    if let Some(file) = &cmd.redirect_file_name {
        write_to_redirect(&mut child, file);
    }

    let status = child.wait().expect("Failed to wait on command").success();
    if status {
        1
    } else {
        0
    }
}

/// Changes the current directory.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_cd(args: &[String]) -> i32 {
    if args.len() < 2 {
        eprintln!("bhshell: expected argument to \"cd\" into");
    } else {
        match std::env::set_current_dir(&args[1]) {
            Ok(_) => {}
            Err(e) => eprintln!("bhshell: {}", e),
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
pub fn write_to_redirect(child: &mut std::process::Child, file: &str) {
    let output = child.stdout.take().unwrap();
    let mut file = File::create(file).expect("Could not open file");
    std::io::copy(&mut output.lock(), &mut file).expect("Could not write to file");
}
