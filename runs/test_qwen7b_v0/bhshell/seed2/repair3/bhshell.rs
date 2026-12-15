use std::io::{self, Write};
use std::process::{Stdio, Command as ShellCommand};
use std::ffi::OsStr;
use crate::input::{self, Command};

pub const BUF_SIZE: usize = 64;

/// Runs the main bhshell loop.
pub fn bhshell_loop() {
    loop {
        let dir = std::env::current_dir().unwrap_or_else(|_| "/".to_string());
        print!("[{}] $ ", dir.display());
        io::stdout().flush().unwrap();

        let mut line = String::new();
        io::stdin().read_line(&mut line).expect("Failed to read line");
        line = line.trim_end().to_string();

        if line.is_empty() {
            continue;
        }

        let mut cmd = input::bhshell_parse(&line);
        if cmd.args.is_empty() {
            println!("Invalid Command");
            continue;
        }

        match execute_command(&mut cmd) {
            Ok(status) => if status != 0 {
                eprintln!("Command exited with non-zero status {}", status);
            },
            Err(e) => eprintln!("Error executing command: {:?}", e),
        }
    }
}

/// Executes the given command.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_execute(cmd: &mut Command) -> i32 {
    execute_command(cmd).map_err(|e| eprintln!("Command execution failed: {:?}", e)).unwrap_or(-1)
}

/// Launches the given command.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_launch(cmd: &mut Command) -> i32 {
    execute_command(cmd).map_err(|e| eprintln!("Command launch failed: {:?}", e)).unwrap_or(-1)
}

/// Changes the current directory.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_cd(args: &[String]) -> i32 {
    if let Some(path) = args.get(1) {
        match std::env::set_current_dir(path) {
            Ok(_) => 1,
            Err(_) => {
                eprintln!("cd: No such file or directory: {}", path);
                0
            }
        }
    } else {
        eprintln!("cd: Expected argument to \"cd\"");
        0
    }
}

/// Prints help information.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_help(_args: &[String]) -> i32 {
    println!("A simple shell built to understand how processes work.");
    println!("The following functions are builtin:");
    for (i, cmd) in bhshell_builtin_commands().iter().enumerate() {
        println!("\t {} {}. {}", i + 1, cmd.name, cmd.description);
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
    bhshell_builtin_commands().len() as i32
}

/// Writes to a redirected file descriptor array.
/// In C, this took an array 'int redirect_fd[2]' and a pointer to 'command'.
pub fn write_to_redirect(_redirect_fd: &[i32; 2], _cmd: &mut Command) {
    unimplemented!()
}

fn execute_command(cmd: &mut Command) -> Result<i32, Box<dyn std::error::Error>> {
    let mut cmd_builder = ShellCommand::new(&cmd.args[0]);

    if let Some(redirect_file_name) = &cmd.redirect_file_name {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(redirect_file_name)?;
        cmd_builder.stdout(Stdio::from(file));
    }

    if let Some(pipe_args) = &cmd.pipe_args {
        let mut pipe_cmd = ShellCommand::new(&pipe_args[0]);
        pipe_cmd.stdin(Stdio::piped());
        let output = pipe_cmd.output()?;
        cmd_builder.stdin(Stdio::piped());
        cmd_builder.stdin(output.stdout);
    }

    let output = cmd_builder.output()?;
    std::io::stdout().write_all(&output.stdout)?;
    std::io::stderr().write_all(&output.stderr)?;

    Ok(output.status.code().unwrap_or(0))
}

struct BuiltInCommand {
    name: &'static str,
    description: &'static str,
    func: fn(&[String]) -> i32,
}

fn bhshell_builtin_commands() -> Vec<BuiltInCommand> {
    vec![
        BuiltInCommand {
            name: "cd",
            description: "change the current directory",
            func: bhshell_cd,
        },
        BuiltInCommand {
            name: "help",
            description: "print help information",
            func: bhshell_help,
        },
        BuiltInCommand {
            name: "exit",
            description: "terminate the shell",
            func: bhshell_exit,
        },
    ]
}
