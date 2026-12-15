use crate::dynamicarr::{self, ArgList};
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
    std::io::read_to_string(std::io::stdin()).expect("Failed to read line")
}

/// Parses a given line into a Command structure.
/// In C, this was returning a 'command*' for the allocated command.
pub fn bhshell_parse(line: &str) -> Command {
    let mut args = Vec::new();
    let mut pipe_args = Vec::new();
    let mut redirect = None;
    let mut current = dynamicarr::DA_ARG;

    for token in line.split_whitespace() {
        match current {
            dynamicarr::DA_ARG => {
                args.push(token.to_string());
                if token == "|" {
                    current = dynamicarr::DA_PIPE_ARG;
                } else if token == ">" {
                    current = dynamicarr::DA_REDIRECT;
                }
            }
            dynamicarr::DA_PIPE_ARG => {
                pipe_args.push(token.to_string());
                if token == ">" {
                    current = dynamicarr::DA_REDIRECT;
                }
            }
            dynamicarr::DA_REDIRECT => {
                redirect = Some(token.to_string());
                current = dynamicarr::DA_ARG;
            }
        }
    }

    Command {
        args,
        pipe_args,
        redirect_file_name: redirect,
    }
}

/// Cleans up and destroys a Command structure.
/// In C, this took 'command* cmd' and freed its data.
pub fn destroy_command(_cmd: Command) {}

/// Creates and returns a new Command structure.
/// In C, this was returning a 'command*'.
pub fn new_command() -> Command {
    Command::default()
}
