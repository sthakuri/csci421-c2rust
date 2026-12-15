use crate::dynamicarr::{get_args, Str};
use std::io::{self, Write};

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
    print!("$ ");
    io::stdout().flush().unwrap();
    let mut line = String::new();
    io::stdin().read_line(&mut line).expect("Failed to read line");
    line.trim_end().to_string()
}

/// Parses a given line into a Command structure.
/// In C, this was returning a 'command*' for the allocated command.
pub fn bhshell_parse(line: &str) -> Command {
    let mut cmd = Command::default();
    let mut args = Vec::new();
    let mut pipe_args = Vec::new();
    let mut redirect_file_name = None;
    let mut current = String::new();
    let mut state = ARG;

    enum State {
        ARG,
        PIPE_ARG,
        REDIRECT,
    }

    use State::*;

    for c in line.chars() {
        match c {
            ' ' | '\t' => {
                if !current.is_empty() {
                    match state {
                        ARG => args.push(current.clone()),
                        PIPE_ARG => pipe_args.push(current.clone()),
                        REDIRECT => redirect_file_name = Some(current.clone()),
                    }
                    current.clear();
                }
            }
            '|' => {
                if !current.is_empty() {
                    match state {
                        ARG => args.push(current.clone()),
                        _ => return Command::default(),
                    }
                    current.clear();
                }
                state = PIPE_ARG;
            }
            '>' => {
                if !current.is_empty() {
                    match state {
                        ARG => args.push(current.clone()),
                        PIPE_ARG => pipe_args.push(current.clone()),
                        _ => return Command::default(),
                    }
                    current.clear();
                }
                state = REDIRECT;
            }
            _ => current.push(c),
        }
    }

    if !current.is_empty() {
        match state {
            ARG => args.push(current.clone()),
            PIPE_ARG => pipe_args.push(current.clone()),
            REDIRECT => redirect_file_name = Some(current.clone()),
        }
    }

    if args.is_empty() {
        return Command::default();
    }

    cmd.args = args;
    cmd.pipe_args = pipe_args;
    cmd.redirect_file_name = redirect_file_name;

    cmd
}

/// Cleans up and destroys a Command structure.
/// In C, this took 'command* cmd' and freed its data.
pub fn destroy_command(_cmd: Command) {
    // In Rust, memory is automatically managed, so no explicit freeing is necessary.
}

/// Creates and returns a new Command structure.
/// In C, this was returning a 'command*'.
pub fn new_command() -> Command {
    Command::default()
}
