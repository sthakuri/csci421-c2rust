use super::bhshell::{bhshell_read_line, bhshell_parse};
use std::default::Default;

/// Represents a command, including its arguments, pipe-arguments,
/// and redirection information, in a safe Rust form.
#[derive(Debug, Default)]
pub struct Command {
    pub args: Vec<String>,
    pub pipe_args: Vec<String>,
    pub redirect_file_name: Option<String>,
}

/// Reads a line of input from the user.
pub fn bhshell_read_line() -> String {
    bhshell_read_line()
}

/// Parses a given line into a Command structure.
pub fn bhshell_parse(line: &str) -> Command {
    bhshell_parse(line)
}

/// Cleans up and destroys a Command structure.
pub fn destroy_command(_cmd: Command) {}

/// Creates and returns a new Command structure.
pub fn new_command() -> Command {
    Command::default()
}
