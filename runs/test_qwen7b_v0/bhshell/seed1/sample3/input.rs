use crate::dynamicarr;
use std::ffi::OsStr;
use std::io::{BufRead, BufReader, Read};
use std::iter::Enumerate;
use std::slice::Iter;

/// Represents a command, including its arguments, pipe-arguments,
/// and redirection information, in a safe Rust form.
#[derive(Debug, Default)]
pub struct Command {
    pub args: Vec<String>,
    pub pipe_args: Vec<String>,
    pub redirect_file_name: Option<String>,
}

impl Command {
    /// Creates a new empty Command instance.
    pub fn new() -> Self {
        Default::default()
    }

    /// Parses a given line into a Command structure.
    /// In C, this was returning a 'command*' for the allocated command.
    pub fn parse(line: &str) -> Self {
        let mut cmd = Command::new();
        let mut chars = line.chars().peekable();
        let mut buffer = String::new();
        let mut mode = Mode::Argument;

        while let Some(c) = chars.next() {
            if c == '\n' || c == '\t' || c == ' ' {
                if !buffer.is_empty() {
                    match mode {
                        Mode::Argument => cmd.args.push(buffer),
                        Mode::PipeArgument => cmd.pipe_args.push(buffer),
                        Mode::Redirect => cmd.redirect_file_name = Some(buffer),
                    }
                    buffer.clear();
                }
                mode = Mode::Argument;
            } else if c == '|' {
                if !buffer.is_empty() {
                    match mode {
                        Mode::Argument => cmd.args.push(buffer),
                        Mode::PipeArgument => cmd.pipe_args.push(buffer),
                        Mode::Redirect => cmd.redirect_file_name = Some(buffer),
                    }
                    buffer.clear();
                }
                mode = Mode::PipeArgument;
            } else if c == '>' {
                if !buffer.is_empty() {
                    match mode {
                        Mode::Argument => cmd.args.push(buffer),
                        Mode::PipeArgument => cmd.pipe_args.push(buffer),
                        Mode::Redirect => cmd.redirect_file_name = Some(buffer),
                    }
                    buffer.clear();
                }
                mode = Mode::Redirect;
            } else {
                buffer.push(c);
            }
        }

        if !buffer.is_empty() {
            match mode {
                Mode::Argument => cmd.args.push(buffer),
                Mode::PipeArgument => cmd.pipe_args.push(buffer),
                Mode::Redirect => cmd.redirect_file_name = Some(buffer),
            }
        }

        cmd
    }

    /// Cleans up and destroys a Command structure.
    /// In C, this took 'command* cmd' and freed its data.
    pub fn destroy(self) {
        // No need to manually free memory in Rust
    }
}

enum Mode {
    Argument,
    PipeArgument,
    Redirect,
}

/// Reads a line of input from the user.
/// In C, this was returning a 'char*'.
pub fn bhshell_read_line() -> String {
    let mut reader = BufReader::new(io::stdin());
    let mut line = String::new();
    reader.read_line(&mut line).expect("Failed to read line");
    line.trim_end_matches('\n').to_string()
}

/// Parses a given line into a Command structure.
/// In C, this was returning a 'command*' for the allocated command.
pub fn bhshell_parse(line: &str) -> Command {
    Command::parse(line)
}

/// Creates and returns a new Command structure.
/// In C, this was returning a 'command*'.
pub fn new_command() -> Command {
    Command::new()
}
