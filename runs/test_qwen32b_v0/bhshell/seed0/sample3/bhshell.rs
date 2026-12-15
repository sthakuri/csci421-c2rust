use crate::input::{Command, new_command, destroy_command};
use std::env;
use std::io::{self, Write};
use std::process::{Command as ProcessCommand, Stdio};
use std::thread;

pub const BUF_SIZE: usize = 64;

pub fn bhshell_loop() {
    let mut status = 1;
    while status != 0 {
        let dir = env::current_dir().unwrap_or_else(|_| {
            eprintln!("Could not get current directory");
            std::process::exit(1);
        });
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

pub fn bhshell_execute(cmd: &mut Command) -> i32 {
    if cmd.args.is_empty() {
        return 1;
    }

    let builtins = ["cd", "help", "exit"];
    match builtins.iter().position(|&b| b == cmd.args[0]) {
        Some(i) => match i {
            0 => bhshell_cd(&cmd.args),
            1 => bhshell_help(&cmd.args),
            2 => bhshell_exit(&cmd.args),
            _ => unreachable!(),
        },
        None => bhshell_launch(cmd),
    }
}

pub fn bhshell_launch(cmd: &mut Command) -> i32 {
    if cmd.pipe_args.is_empty() {
        let output = if let Some(ref file) = cmd.redirect_file_name {
            ProcessCommand::new(&cmd.args[0])
                .args(&cmd.args[1..])
                .stdout(Stdio::piped())
                .output()
                .expect("Failed to execute command")
        } else {
            ProcessCommand::new(&cmd.args[0])
                .args(&cmd.args[1..])
                .status()
                .expect("Failed to execute command")
        };

        if !output.status.success() {
            eprintln!("bhshell: {}", String::from_utf8_lossy(&output.stderr));
        }

        if let Some(ref file) = cmd.redirect_file_name {
            let mut file = std::fs::File::create(file).expect("Could not open file");
            file.write_all(&output.stdout).expect("Could not write to file");
        }

        return 1;
    }

    let (tx, rx) = std::sync::mpsc::channel();

    thread::spawn(move || {
        let mut first_child = ProcessCommand::new(&cmd.args[0])
            .args(&cmd.args[1..])
            .stdout(Stdio::piped())
            .spawn()
            .expect("Failed to execute command");

        let stdout = first_child.stdout.take().expect("Failed to capture stdout");

        let mut second_child = ProcessCommand::new(&cmd.pipe_args[0])
            .args(&cmd.pipe_args[1..])
            .stdin(stdout)
            .stdout(Stdio::piped())
            .spawn()
            .expect("Failed to execute command");

        let output = second_child.wait_with_output().expect("Failed to execute command");

        tx.send(output.status.success()).unwrap();
    });

    if rx.recv().unwrap() {
        if let Some(ref file) = cmd.redirect_file_name {
            let output = ProcessCommand::new(&cmd.args[0])
                .args(&cmd.args[1..])
                .stdout(Stdio::piped())
                .output()
                .expect("Failed to execute command");

            let mut file = std::fs::File::create(file).expect("Could not open file");
            file.write_all(&output.stdout).expect("Could not write to file");
        }
    }

    1
}

pub fn bhshell_cd(args: &[String]) -> i32 {
    if args.len() < 2 {
        eprintln!("bhshell: expected argument to \"cd\" into");
    } else if env::set_current_dir(&args[1]).is_err() {
        eprintln!("bhshell: could not change directory to {}", args[1]);
    }
    1
}

pub fn bhshell_help(_args: &[String]) -> i32 {
    println!("A simple shell built to understand how processes work.");
    println!("The following functions are builtin:");
    for (i, builtin) in ["cd", "help", "exit"].iter().enumerate() {
        println!("\t {}. {}", i + 1, builtin);
    }
    1
}

pub fn bhshell_exit(_args: &[String]) -> i32 {
    0
}

pub fn bhshell_num_builtins() -> i32 {
    3
}

pub fn write_to_redirect(_redirect_fd: &mut [i32; 2], _cmd: &mut Command) {
    unimplemented!()
}

fn bhshell_read_line() -> String {
    let mut line = String::new();
    io::stdin().read_line(&mut line).expect("Failed to read line");
    line.trim_end().to_string()
}

fn bhshell_parse(line: &str) -> Command {
    let mut cmd = new_command();
    let mut current_arg = String::new();
    let mut in_pipe = false;
    let mut in_redirect = false;

    for c in line.chars() {
        match c {
            ' ' | '\t' => {
                if !current_arg.is_empty() {
                    if in_pipe {
                        cmd.pipe_args.push(current_arg.clone());
                    } else if in_redirect {
                        cmd.redirect_file_name = Some(current_arg.clone());
                    } else {
                        cmd.args.push(current_arg.clone());
                    }
                    current_arg.clear();
                }
            }
            '|' => {
                if !current_arg.is_empty() {
                    cmd.args.push(current_arg.clone());
                    current_arg.clear();
                }
                in_pipe = true;
            }
            '>' => {
                if !current_arg.is_empty() {
                    if in_pipe {
                        cmd.pipe_args.push(current_arg.clone());
                    } else {
                        cmd.args.push(current_arg.clone());
                    }
                    current_arg.clear();
                }
                in_redirect = true;
            }
            _ => current_arg.push(c),
        }
    }

    if !current_arg.is_empty() {
        if in_pipe {
            cmd.pipe_args.push(current_arg);
        } else if in_redirect {
            cmd.redirect_file_name = Some(current_arg);
        } else {
            cmd.args.push(current_arg);
        }
    }

    cmd
}
