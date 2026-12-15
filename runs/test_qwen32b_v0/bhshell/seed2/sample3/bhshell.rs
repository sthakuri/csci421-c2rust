use crate::input::Command;
use std::process::{Command as ProcessCommand, Stdio};
use std::thread;
use std::io::{self, Read, Write};

pub const BUF_SIZE: usize = 64;

pub fn bhshell_loop() {
    loop {
        let current_dir = std::env::current_dir().expect("Failed to get current directory");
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

pub fn bhshell_execute(cmd: &mut Command) -> i32 {
    if cmd.args.is_empty() {
        return 1;
    }

    let builtins = vec!["cd", "help", "exit"];
    let func = match builtins.iter().position(|&b| b == cmd.args[0]) {
        Some(index) => match index {
            0 => bhshell_cd,
            1 => bhshell_help,
            2 => bhshell_exit,
            _ => unreachable!(),
        },
        None => return bhshell_launch(cmd),
    };
    func(&cmd.args)
}

pub fn bhshell_launch(cmd: &mut Command) -> i32 {
    let mut child = ProcessCommand::new(&cmd.args[0])
        .args(&cmd.args[1..]);

    if let Some(ref pipe_args) = cmd.pipe_args {
        let mut pipe_child = ProcessCommand::new(&pipe_args[0])
            .args(&pipe_args[1..])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("Failed to execute pipe command");

        child.stdout(Stdio::piped())
            .stdin(Stdio::piped());

        let (mut pipe_stdin, pipe_stdout) = (pipe_child.stdin.take().unwrap(), pipe_child.stdout.take().unwrap());
        let pipe_process = pipe_child.id();

        let (child_stdin, child_stdout) = (child.stdin.take().unwrap(), child.stdout.take().unwrap());
        let child_process = child.spawn().expect("Failed to execute command");

        thread::spawn(move || {
            let mut buffer = Vec::new();
            pipe_stdout.read_to_end(&mut buffer).expect("Failed to read from pipe stdout");
            child_stdin.write_all(&buffer).expect("Failed to write to child stdin");
        });

        let pipe_status = pipe_child.wait().expect("Failed to wait on pipe command");
        let child_status = child.wait().expect("Failed to wait on child command");

        if pipe_status.success() && child_status.success() {
            1
        } else {
            0
        }
    } else {
        let mut child = child.spawn().expect("Failed to execute command");

        if let Some(ref redirect_file) = cmd.redirect_file_name {
            let output = child.wait_with_output().expect("Failed to execute command");
            let mut file = std::fs::File::create(redirect_file).expect("Failed to open file for writing");
            file.write_all(&output.stdout).expect("Failed to write to file");
        } else {
            let status = child.wait().expect("Failed to wait on command");
            if status.success() {
                1
            } else {
                0
            }
        }
    }
}

pub fn bhshell_cd(args: &[String]) -> i32 {
    if args.len() < 2 {
        eprintln!("bhshell: expected argument to \"cd\" into");
        1
    } else {
        match std::env::set_current_dir(&args[1]) {
            Ok(_) => 1,
            Err(e) => {
                eprintln!("bhshell: {}", e);
                1
            }
        }
    }
}

pub fn bhshell_help(_args: &[String]) -> i32 {
    println!("A simple shell built to understand how processes work.");
    println!("The following functions are builtin:");
    let builtins = vec!["cd", "help", "exit"];
    for (i, builtin) in builtins.iter().enumerate() {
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
    // This function is replaced by the logic in bhshell_launch
}
