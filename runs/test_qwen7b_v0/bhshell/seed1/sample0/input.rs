use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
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
    use std::io::{self, Write};

    let mut buffer = String::with_capacity(BUF_SIZE);
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut buffer).expect("Failed to read line");
    buffer.trim_end().into()
}

/// Parses a given line into a Command structure.
/// In C, this was returning a 'command*' for the allocated command.
pub fn bhshell_parse(line: &str) -> Command {
    let mut args = Vec::new();
    let mut pipe_args = Vec::new();
    let mut redirect_file_name = None;
    let mut current_arg = None;
    let mut current_type = ParseType::Args;

    for token in line.split_whitespace() {
        match current_type {
            ParseType::Args => {
                if token == "|" {
                    current_type = ParseType::PipeArgs;
                } else if token == ">" {
                    current_type = ParseType::Redirect;
                } else {
                    args.push(token.to_string());
                }
            },
            ParseType::PipeArgs => {
                if token == ">" {
                    current_type = ParseType::Redirect;
                } else {
                    pipe_args.push(token.to_string());
                }
            },
            ParseType::Redirect => {
                redirect_file_name = Some(token.to_string());
                current_type = ParseType::Args;
            },
        }
    }

    Command {
        args,
        pipe_args,
        redirect_file_name,
    }
}

/// Cleans up and destroys a Command structure.
/// In C, this took 'command* cmd' and freed its data.
pub fn destroy_command(_cmd: Command) {
    // No-op in Rust since all memory is automatically managed
}

/// Creates and returns a new Command structure.
/// In C, this was returning a 'command*'.
pub fn new_command() -> Command {
    Command::default()
}

#[derive(PartialEq)]
enum ParseType {
    Args,
    PipeArgs,
    Redirect,
}
