use crate::dynamicarr;
use std::io::{self, Read};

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
    let mut buffer = String::new();
    io::stdin().read_line(&mut buffer).expect("Failed to read line");
    buffer.trim_end().to_string()
}

/// Parses a given line into a Command structure.
/// In C, this was returning a 'command*' for the allocated command.
pub fn bhshell_parse(line: &str) -> Command {
    let mut cmd = Command::default();
    let mut parts = line.split_whitespace();
    let mut prev_part = None;

    while let Some(part) = parts.next() {
        if part == "|" {
            if let Some(prev_part) = prev_part.take() {
                cmd.args.push(prev_part.to_string());
            }
            prev_part = None;
        } else if part == ">" {
            if let Some(prev_part) = prev_part.take() {
                cmd.args.push(prev_part.to_string());
            }
            prev_part = Some(parts.next().unwrap_or_default().to_string());
        } else {
            if let Some(ref mut prev_part) = prev_part {
                prev_part.push(' ');
                prev_part.push_str(part);
            } else {
                prev_part = Some(part.to_string());
            }
        }
    }

    if let Some(prev_part) = prev_part {
        cmd.args.push(prev_part);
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
