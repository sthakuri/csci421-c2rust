use crate::input::{self, Command};
use std::env;
use std::ffi::OsStr;
use std::fs::File;
use std::io::{Read, Write};
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::ptr;

const BH_SHELL_BUILTIN_STR: [&str; 3] = ["cd", "help", "exit"];
const BH_SHELL_BUILTIN_FUNC: [fn(&[String]) -> i32; 3] = [bhshell_cd, bhshell_help, bhshell_exit];

pub const BUF_SIZE: usize = 64;

/// Runs the main bhshell loop.
pub fn bhshell_loop() {
    loop {
        print!("[{}] $ ", env::var("PWD").unwrap_or_else(|_| ".".to_string()));
        io::stdout().flush().unwrap();

        let mut line = String::with_capacity(BUF_SIZE);
        io::stdin().read_line(&mut line).expect("Failed to read line");

        let mut cmd = input::bhshell_parse(&line.trim());
        if cmd.args.is_empty() {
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

    let is_builtin = BH_SHELL_BUILTIN_STR.iter().enumerate().any(|(i, &builtin)| builtin == cmd.args[0]);
    if is_builtin {
        return (BH_SHELL_BUILTIN_FUNC[BH_SHELL_BUILTIN_STR.iter().position(|&builtin| builtin == cmd.args[0]).unwrap()])(cmd.args.as_slice());
    }

    bhshell_launch(cmd)
}

/// Launches the given command.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_launch(cmd: &mut Command) -> i32 {
    let mut child = Command::new(&cmd.args[0])
        .args(&cmd.args[1..])
        .stdout(if let Some(ref filename) = cmd.redirect_file_name {
            File::create(filename).map(|f| Stdio::from(f)).ok()
        } else {
            None
        })
        .stderr(io::stderr())
        .spawn()
        .expect("Failed to launch command");

    if let Some(ref filename) = cmd.redirect_file_name {
        let mut output = String::new();
        child.stdout.take().unwrap().read_to_string(&mut output).unwrap();
        fs::write(filename, output).unwrap();
    }

    if let Some(mut pipe_child) = cmd.pipe_args.as_mut().and_then(|pipe_args| {
        let mut pipe_cmd = Command::new(&pipe_args[0])
            .args(&pipe_args[1..])
            .stdin(child.stdout.take().unwrap())
            .stdout(File::create("/dev/null").unwrap())
            .spawn()
            .ok()
        );

        if let Some(ref filename) = cmd.redirect_file_name {
            let mut output = String::new();
            pipe_cmd.stdout.take().unwrap().read_to_string(&mut output).unwrap();
            fs::write(filename, output).unwrap();
        }

        Some(pipe_cmd)
    }) {
        let status_code = pipe_child.wait().expect("Failed to wait for pipe child").code().unwrap_or(1);
        status_code
    } else {
        child.wait().expect("Failed to wait for child").code().unwrap_or(1)
    }
}

/// Changes the current directory.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_cd(args: &[String]) -> i32 {
    if args.len() < 2 {
        eprintln!("bhshell: expected argument to \"cd\" into");
        return 1;
    }

    match env::set_current_dir(&args[1]) {
        Ok(_) => 1,
        Err(e) => {
            eprintln!("{}", e);
            1
        }
    }
}

/// Prints help information.
/// Returns an integer status code (C equivalent of int).
pub fn bhshell_help(_args: &[String]) -> i32 {
    println!(
        "A simple shell built to understand how processes work.\nThe following functions are builtin:"
    );
    for (i, &builtin) in BH_SHELL_BUILTIN_STR.iter().enumerate() {
        println!("\t {} {}", i + 1, builtin);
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
    BH_SHELL_BUILTIN_STR.len() as i32
}

/// Writes to a redirected file descriptor array.
/// In C, this took an array 'int redirect_fd[2]' and a pointer to 'command'.
pub fn write_to_redirect(_redirect_fd: &mut [i32; 2], _cmd: &mut Command) {
    unimplemented!()
}
