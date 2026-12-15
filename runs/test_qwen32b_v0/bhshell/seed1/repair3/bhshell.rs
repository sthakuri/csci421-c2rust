use crate::input::{bhshell_parse, bhshell_read_line, Command};
use std::process::{Command as ProcessCommand, Stdio};
use std::fs::File;
use std::io::{self, Write, BufReader, Read};
use std::os::unix::io::{FromRawFd, IntoRawFd};

pub const BUF_SIZE: usize = 64;

/// Runs the main bhshell loop.
pub fn bhshell_loop() {
    loop {
        let current_dir = std::env::current_dir().unwrap_or_else(|_| {
            eprintln!("Error getting current directory");
            std::process::exit(1);
        });

        print!("[{}] $ ", current_dir.display());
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
    for (i, &builtin) in builtins.iter().enumerate() {
        if cmd.args[0] == builtin {
            match i {
                0 => return bhshell_cd(&cmd.args),
                1 => return bhshell_help(&cmd.args),
                2 => return bhshell_exit(&cmd.args),
                _ => unreachable!(),
            }
        }
    }
    bhshell_launch(cmd)
}

/// Launches the given command.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_launch(cmd: &mut Command) -> i32 {
    let mut process = ProcessCommand::new(&cmd.args[0]);
    process.args(&cmd.args[1..]);

    if let Some(ref pipe_args) = cmd.pipe_args {
        let mut pipe_process = ProcessCommand::new(&pipe_args[0]);
        pipe_process.args(&pipe_args[1..]);

        let (reader, writer) = std::os::unix::pipe().expect("Failed to create pipe");

        process.stdout(Stdio::from(writer));
        pipe_process.stdin(Stdio::from(reader));

        let process_handle = process.spawn().expect("Failed to execute command");
        let pipe_handle = pipe_process.spawn().expect("Failed to execute piped command");

        let process_status = process_handle.wait().expect("Failed to wait for command");
        let pipe_status = pipe_handle.wait().expect("Failed to wait for piped command");

        if let Some(ref redirect_file_name) = cmd.redirect_file_name {
            let output = File::create(redirect_file_name).expect("Failed to open file for redirection");
            let mut output_writer = io::BufWriter::new(output);
            let stdout = pipe_handle.stdout.take().expect("Failed to take stdout");
            let mut stdout_reader = BufReader::new(stdout);
            let mut buffer = String::new();
            stdout_reader.read_to_string(&mut buffer).expect("Failed to read stdout");
            output_writer.write_all(buffer.as_bytes()).expect("Failed to write to file");
            output_writer.flush().expect("Failed to flush file");
        }

        if process_status.success() && pipe_status.success() {
            return 1;
        }
    } else if let Some(ref redirect_file_name) = cmd.redirect_file_name {
        process.stdout(Stdio::piped());
        let process_handle = process.spawn().expect("Failed to execute command");

        let output = File::create(redirect_file_name).expect("Failed to open file for redirection");
        let mut output_writer = io::BufWriter::new(output);
        let stdout = process_handle.stdout.take().expect("Failed to take stdout");
        let mut stdout_reader = BufReader::new(stdout);
        let mut buffer = String::new();
        stdout_reader.read_to_string(&mut buffer).expect("Failed to read stdout");
        output_writer.write_all(buffer.as_bytes()).expect("Failed to write to file");
        output_writer.flush().expect("Failed to flush file");

        let status = process_handle.wait().expect("Failed to wait for command");
        if status.success() {
            return 1;
        }
    } else {
        let status = process.status().expect("Failed to execute command");
        if status.success() {
            return 1;
        }
    }

    0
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
    unimplemented!() // Not needed in the current implementation using Rust's File API
}
