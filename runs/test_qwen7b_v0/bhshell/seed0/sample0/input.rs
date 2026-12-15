use crate::{dynamicarr::ArgList, Str};
use std::collections::VecDeque;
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
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");
    input.trim().into()
}

/// Parses a given line into a Command structure.
/// In C, this was returning a 'command*' for the allocated command.
pub fn bhshell_parse(line: &str) -> Command {
    let mut cmd = Command::default();
    let mut args = vec![];
    let mut pipe_args = vec![];
    let mut redirect = None;
    let mut is_pipe_arg = false;
    let mut is_redirect = false;

    for token in line.split_whitespace() {
        if token == "|" {
            is_pipe_arg = true;
        } else if token == ">" {
            is_redirect = true;
        } else {
            if is_pipe_arg {
                pipe_args.push(token.to_string());
                is_pipe_arg = false;
            } else if is_redirect {
                redirect = Some(token.to_string());
                is_redirect = false;
            } else {
                args.push(token.to_string());
            }
        }
    }

    if !args.is_empty() {
        cmd.args = args;
    }
    if !pipe_args.is_empty() {
        cmd.pipe_args = pipe_args;
    }
    if let Some(r) = redirect {
        cmd.redirect_file_name = Some(r);
    }

    cmd
}

/// Cleans up and destroys a Command structure.
/// In C, this took 'command* cmd' and freed its data.
pub fn destroy_command(_cmd: Command) {
    // Nothing to do here since Command has no owned fields that need freeing.
}

/// Creates and returns a new Command structure.
/// In C, this was returning a 'command*'.
pub fn new_command() -> Command {
    Command::default()
}
