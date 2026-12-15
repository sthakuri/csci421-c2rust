use crate::dynamicarr::*;
use std::ffi::CString;
use std::fs::File;
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::os::unix::io::{AsRawFd, RawFd};
use std::process::{Command, Stdio};
use std::sync::mpsc::channel;
use std::thread;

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
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");
    input.trim_end().to_string()
}

/// Parses a given line into a Command structure.
/// In C, this was returning a 'command*' for the allocated command.
pub fn bhshell_parse(line: &str) -> Command {
    let mut parts = line.split_whitespace();
    let mut cmd = Command::default();

    while let Some(part) = parts.next() {
        if part == "|" {
            break;
        }
        cmd.args.push(part.to_string());
    }

    if let Some(part) = parts.next() {
        if part.starts_with(">") {
            cmd.redirect_file_name = Some(part.trim_start_matches('>').to_string());
        } else {
            cmd.pipe_args.push(part.to_string());
        }
    }

    while let Some(part) = parts.next() {
        cmd.pipe_args.push(part.to_string());
    }

    cmd
}

/// Cleans up and destroys a Command structure.
/// In C, this took 'command* cmd' and freed its data.
pub fn destroy_command(cmd: Command) {
    drop(cmd);
}

/// Creates and returns a new Command structure.
/// In C, this was returning a 'command*'.
pub fn new_command() -> Command {
    Command::default()
}
