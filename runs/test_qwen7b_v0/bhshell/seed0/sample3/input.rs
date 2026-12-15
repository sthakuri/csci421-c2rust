use crate::dynamicarr::ArgList;
use std::ffi::CString;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::unix::prelude::*;
use std::path::Path;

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
pub fn bhshell_read_line() -> Option<String> {
    let mut reader = BufReader::new(io::stdin());
    let mut line = String::new();
    match reader.read_line(&mut line) {
        Ok(n) if n == 0 => None,
        Ok(_) => Some(line.trim().to_string()),
        Err(_) => None,
    }
}

/// Parses a given line into a Command structure.
/// In C, this was returning a 'command*' for the allocated command.
pub fn bhshell_parse(line: &str) -> Command {
    let mut cmd = Command::default();
    let mut current_arg_type = ArgType::ARG;
    let mut current_arg = String::new();
    let mut args = ArgList::default();
    let mut pipe_args = ArgList::default();
    let mut redirect_file_name = None;

    for ch in line.chars() {
        if ch.is_whitespace() {
            if !current_arg.is_empty() {
                match current_arg_type {
                    ArgType::ARG => {
                        args.items.push(current_arg.clone());
                    }
                    ArgType::PIPE_ARG => {
                        pipe_args.items.push(current_arg.clone());
                    }
                    ArgType::REDIRECT => {
                        redirect_file_name = Some(current_arg.clone());
                    }
                }
                current_arg.clear();
            }
            current_arg_type = ArgType::ARG;
        } else if ch == '|' {
            if !current_arg.is_empty() {
                args.items.push(current_arg.clone());
            }
            args.items.push(String::from("|"));
            current_arg.clear();
            current_arg_type = ArgType::PIPE_ARG;
        } else if ch == '>' {
            if !current_arg.is_empty() {
                args.items.push(current_arg.clone());
            }
            args.items.push(String::from(">"));
            current_arg.clear();
            current_arg_type = ArgType::REDIRECT;
        } else {
            current_arg.push(ch);
        }
    }

    if !current_arg.is_empty() {
        match current_arg_type {
            ArgType::ARG => {
                args.items.push(current_arg.clone());
            }
            ArgType::PIPE_ARG => {
                pipe_args.items.push(current_arg.clone());
            }
            ArgType::REDIRECT => {
                redirect_file_name = Some(current_arg.clone());
            }
        }
    }

    cmd.args = get_args(&args);
    cmd.pipe_args = if pipe_args.items.len() > 0 {
        get_args(&pipe_args)
    } else {
        Vec::new()
    };
    cmd.redirect_file_name = redirect_file_name;
    cmd
}

/// Cleans up and destroys a Command structure.
/// In C, this took 'command* cmd' and freed its data.
pub fn destroy_command(cmd: Command) {
    // No-op in Rust
}

/// Creates and returns a new Command structure.
/// In C, this was returning a 'command*'.
pub fn new_command() -> Command {
    Command::default()
}

enum ArgType {
    ARG,
    PIPE_ARG,
    REDIRECT,
}
