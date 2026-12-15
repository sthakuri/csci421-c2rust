use crate::dynamicarr::{get_args, get_string};
use std::str::FromStr;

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
    std::io::stdin().read_line(&mut input).expect("Failed to read line");
    input.trim_end().to_string()
}

/// Parses a given line into a Command structure.
/// In C, this was returning a 'command*' for the allocated command.
pub fn bhshell_parse(line: &str) -> Command {
    let mut args = VecDeque::new();
    let mut pipe_args = VecDeque::new();
    let mut s = String::new();
    let mut redirect = None;
    let mut current = ARG;

    for c in line.chars() {
        match c {
            ' ' | '\t' => {
                if !s.is_empty() {
                    let string = s.clone();
                    s.clear();
                    match current {
                        ARG => args.push_back(string),
                        PIPE_ARG => pipe_args.push_back(string),
                        REDIRECT => redirect = Some(string),
                    }
                }
            }
            '|' => {
                if !s.is_empty() {
                    let string = s.clone();
                    s.clear();
                    match current {
                        ARG => {
                            args.push_back(string);
                            args.push_back(String::from(""));
                        }
                        _ => return Command::default(),
                    }
                }
                current = PIPE_ARG;
            }
            '>' => {
                if !s.is_empty() {
                    let string = s.clone();
                    s.clear();
                    match current {
                        ARG => {
                            args.push_back(string);
                            args.push_back(String::from(""));
                        }
                        PIPE_ARG => {
                            pipe_args.push_back(string);
                            pipe_args.push_back(String::from(""));
                        }
                        _ => return Command::default(),
                    }
                }
                current = REDIRECT;
            }
            _ => s.push(c),
        }
    }

    if !s.is_empty() {
        let string = s.clone();
        s.clear();
        match current {
            ARG => args.push_back(string),
            PIPE_ARG => pipe_args.push_back(string),
            REDIRECT => redirect = Some(string),
        }
    }

    if args.is_empty() {
        return Command::default();
    }

    Command {
        args: get_args(&ArgList {
            items: args,
            position: 0,
            bufsize: 0,
        }),
        pipe_args: get_args(&ArgList {
            items: pipe_args,
            position: 0,
            bufsize: 0,
        }),
        redirect_file_name: redirect,
    }
}

/// Cleans up and destroys a Command structure.
/// In C, this took 'command* cmd' and freed its data.
pub fn destroy_command(_cmd: Command) {
    // No need to do anything in Rust as the memory is managed automatically.
}

/// Creates and returns a new Command structure.
/// In C, this was returning a 'command*'.
pub fn new_command() -> Command {
    Command::default()
}

enum ARG_TYPE {
    ARG,
    PIPE_ARG,
    REDIRECT,
}

use ARG_TYPE::*;
