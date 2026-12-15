use crate::input::{Command, bhshell_parse};
use std::io::{self, Write};
use std::process::{Command as ProcessCommand, Stdio};
use std::thread;
use std::sync::mpsc;

const BUILTINS: [&str; 3] = ["cd", "help", "exit"];
const BUILTIN_FUNCS: [fn(&[String]) -> i32; 3] = [bhshell_cd, bhshell_help, bhshell_exit];

/// Runs the main bhshell loop.
pub fn bhshell_loop() {
    let mut status = 1;
    while status != 0 {
        let current_dir = std::env::current_dir().unwrap_or_else(|_| {
            eprintln!("Failed to get current directory");
            std::process::exit(1);
        });
        print!("[{}] $ ", current_dir.display());
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read line");

        let cmd = bhshell_parse(input.trim_end());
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

    for (i, builtin) in BUILTINS.iter().enumerate() {
        if cmd.args[0] == *builtin {
            return BUILTIN_FUNCS[i](&cmd.args);
        }
    }
    bhshell_launch(cmd)
}

/// Launches the given command.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_launch(cmd: &mut Command) -> i32 {
    let mut child_process = ProcessCommand::new(&cmd.args[0])
        .args(&cmd.args[1..])
        .stdout(Stdio::piped())
        .spawn()
        .expect("Failed to execute command");

    let mut pipe_process = None;
    if !cmd.pipe_args.is_empty() {
        pipe_process = Some(
            ProcessCommand::new(&cmd.pipe_args[0])
                .args(&cmd.pipe_args[1..])
                .stdin(child_process.stdout.take().unwrap())
                .stdout(Stdio::piped())
                .spawn()
                .expect("Failed to execute piped command"),
        );
    }

    let (tx, rx) = mpsc::channel();
    if let Some(mut pipe_proc) = pipe_process {
        thread::spawn(move || {
            let output = pipe_proc.wait_with_output().expect("Failed to wait on piped process");
            tx.send(output.stdout).unwrap();
        });

        let output = child_process.wait_with_output().expect("Failed to wait on process");
        let pipe_output = rx.recv().unwrap();

        if let Some(file_name) = &cmd.redirect_file_name {
            write_to_redirect(&output.stdout, &pipe_output, file_name);
        }
    } else {
        let output = child_process.wait_with_output().expect("Failed to wait on process");
        if let Some(file_name) = &cmd.redirect_file_name {
            write_to_redirect(&output.stdout, &[], file_name);
        }
    }

    1
}

/// Changes the current directory.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_cd(args: &[String]) -> i32 {
    if args.len() < 2 {
        eprintln!("bhshell: expected argument to \"cd\" into");
    } else {
        std::env::set_current_dir(&args[1]).unwrap_or_else(|_| {
            eprintln!("bhshell: could not change directory to {}", args[1]);
        });
    }
    1
}

/// Prints help information.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_help(_args: &[String]) -> i32 {
    println!("A simple shell built to understand how processes work.");
    println!("The following functions are builtin:");
    for (i, builtin) in BUILTINS.iter().enumerate() {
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
    BUILTINS.len() as i32
}

/// Writes to a redirected file descriptor array.
/// In C, this took an array 'int redirect_fd[2]' and a pointer to 'command'.
pub fn write_to_redirect(stdout: &[u8], pipe_stdout: &[u8], file_name: &str) {
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(file_name)
        .expect("Could not open file");

    let data = if pipe_stdout.is_empty() {
        stdout
    } else {
        pipe_stdout
    };

    file.write_all(data).expect("Could not write to file");
}
