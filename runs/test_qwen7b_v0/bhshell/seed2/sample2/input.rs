use crate::dynamicarr;
use std::io::{self, BufRead};
use std::os::unix::ffi::OsStrExt;

/// Represents a command, including its arguments, pipe-arguments,
/// and redirection information, in a safe Rust form.
#[derive(Debug, Default)]
pub struct Command {
    pub args: Vec<String>,
    pub pipe_args: Vec<String>,
    pub redirect_file_name: Option<String>,
}

/// Reads a line of input from the user.
/// In C, this was returning a 'char*'.
pub fn bhshell_read_line() -> String {
    io::stdin().lock().lines().next().unwrap().unwrap()
}

/// Parses a given line into a Command structure.
/// In C, this was returning a 'command*' for the allocated command.
pub fn bhshell_parse(line: &str) -> Command {
    let mut cmd = Command::default();
    let mut args = line.split_whitespace();
    let mut last_arg = None;

    while let Some(arg) = args.next() {
        if arg == "|" {
            if let Some(last_arg) = last_arg.take() {
                cmd.args.push(last_arg);
            }
            last_arg = None;
        } else if arg == ">" {
            if let Some(last_arg) = last_arg.take() {
                cmd.args.push(last_arg);
            }
            last_arg = None;
        } else {
            if last_arg.is_none() {
                last_arg = Some(arg.to_string());
            }
        }
    }

    if let Some(arg) = last_arg {
        cmd.args.push(arg);
    }

    if cmd.args.contains(&">".to_string()) {
        if let Some(pos) = cmd.args.iter().position(|arg| arg == ">") {
            cmd.redirect_file_name = Some(cmd.args.remove(pos + 1));
        }
    }

    if cmd.args.contains(&"|".to_string()) {
        let pipe_pos = cmd.args.iter().position(|arg| arg == "|").unwrap();
        cmd.pipe_args = cmd.args.split_off(pipe_pos + 1);
        cmd.args.truncate(pipe_pos);
    }

    cmd
}

/// Cleans up and destroys a Command structure.
/// In C, this took 'command* cmd' and freed its data.
pub fn destroy_command(mut cmd: Command) {
    cmd.args.clear();
    cmd.pipe_args.clear();
    cmd.redirect_file_name.take();
}

/// Creates and returns a new Command structure.
/// In C, this was returning a 'command*'.
pub fn new_command() -> Command {
    Command::default()
}
